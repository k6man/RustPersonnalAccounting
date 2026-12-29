//! Thread worker unique : rechargement du ledger hors UI thread **et**
//! écritures (jalon 5) via les garanties du writer de `rpa-core`
//! (pré-vérification sur copie scratch, atomicité, revalidation).
//!
//! Architecture :
//! - UI / watcher → `Sender<Command>` ; worker → `Receiver<LoadOutcome>` ;
//! - un seul worker : les commandes (rechargements et écritures) sont
//!   sérialisées, le debounce écrête les rafales du watcher ;
//! - la boucle UI (ratatui) redessine à chaque itération : le worker n'a pas
//!   besoin de demander un repaint explicite.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

use rust_decimal::Decimal;
use rustledger_core::{Directive, IncompleteAmount, NaiveDate};

use crate::saisie::{Brouillon, Empreinte};
use crate::viewmodel::{self, UiData};
use rpa_core::importer::ImporterProfile;

/// Une transaction extraite par `rledger extract` — pour aperçu avant écriture.
/// Contient l'essentiel pour l'affichage et la confirmation utilisateur.
#[derive(Debug, Clone, PartialEq)]
pub struct TransactionImportee {
    /// Date de la transaction.
    pub date: NaiveDate,
    /// Flag : `'*'` (pointée) ou `'!'` (en attente).
    pub flag: char,
    /// Tiers (payee) — peut être absent.
    pub tiers: Option<String>,
    /// Libellé (narration).
    pub libelle: String,
    /// Tags (ex: `#courses #alimentation`).
    pub tags: Vec<String>,
    /// Liens (ex: `^facture-123`).
    pub liens: Vec<String>,
    /// Postings : (compte, montant, devise). Le montant inclut le signe.
    pub postings: Vec<(String, Decimal, String)>,
    /// Compte cible déduit du premier posting (celui qui correspond au profil).
    pub compte_cible: String,
    /// Devise principale (du premier posting significatif).
    pub devise: String,
    /// Avertissements/notes du parseur (ex: compte par défaut utilisé).
    pub avertissements: Vec<String>,
}

impl TransactionImportee {
    /// Compte de contrepartie : premier posting qui n'est pas le compte du
    /// profil (la catégorie proposée pour cette ligne d'import).
    #[must_use]
    pub fn compte_contrepartie(&self) -> Option<&str> {
        self.postings
            .iter()
            .find(|(compte, _, _)| compte != &self.compte_cible)
            .map(|(compte, _, _)| compte.as_str())
    }

    /// Remplace le compte de contrepartie (aucun effet s'il n'y en a pas :
    /// une ligne sans contrepartie n'est pas modifiée au hasard).
    pub fn remplacer_contrepartie(&mut self, compte: &str) {
        let cible = self.compte_cible.clone();
        if let Some(posting) = self
            .postings
            .iter_mut()
            .find(|(compte_actuel, _, _)| *compte_actuel != cible)
        {
            posting.0 = compte.to_string();
        }
    }

    /// Convertit en `Brouillon` pour réutiliser la validation de forme +
    /// l'écriture via le writer existant.
    pub fn vers_brouillon(&self) -> Brouillon {
        let mut lignes = Vec::new();
        for (compte, montant, devise) in &self.postings {
            // Decimal::Display inclut déjà le signe pour les négatifs.
            let montant_str = format!("{montant} {devise}");
            lignes.push(crate::saisie::LigneBrouillon {
                compte: compte.clone(),
                montant: montant_str,
            });
        }
        Brouillon {
            date: self.date.to_string(),
            flag: self.flag,
            tiers: self.tiers.clone().unwrap_or_default(),
            libelle: self.libelle.clone(),
            tags: self.tags.join(" "),
            liens: self.liens.join(" "),
            lignes,
            origines: Vec::new(),
        }
    }
}

/// Envoie une valeur sur un canal sans paniquer si le recepteur est ferme.
/// Loggue un avertissement si le message est perdu (canal deconecte).
fn send_sans_panique<T>(tx: &Sender<T>, valeur: T, contexte: &str) {
    if let Err(e) = tx.send(valeur) {
        eprintln!("⚠ canal du worker ferme ({contexte}), message perdu : {e}");
    }
}

/// Commandes de l'UI / du watcher vers le worker.
#[derive(Debug)]
pub enum Command {
    /// Recharger et revalider le ledger complet.
    Reload,
    /// Écrire une nouvelle transaction (fichier mensuel de sa date).
    Ecrire(Brouillon),
    /// Remplacer une transaction existante (même date : span exact ;
    /// autre date : suppression + réinsertion triée).
    Modifier {
        index: usize,
        empreinte: Empreinte,
        brouillon: Brouillon,
    },
    /// Supprimer une transaction existante.
    Supprimer { index: usize, empreinte: Empreinte },
    /// Éditeur de budget : modifier la cellule (1ᵉʳ jour du mois, compte) —
    /// remplacement chirurgical ou insertion de supersession.
    CelluleBudget {
        annee: i16,
        date: NaiveDate,
        compte: String,
        /// Devise de la ligne éditée (deux lignes de même compte en devises
        /// différentes restent distinctes).
        devise: String,
        montant: rust_decimal::Decimal,
    },
    /// Éditeur de budget : écrire le commentaire d'une ligne (compte) dans
    /// le fichier de l'année — ligne `; note` au-dessus de la première
    /// directive du compte ; texte vide = suppression.
    CommentaireBudget {
        annee: i16,
        compte: String,
        texte: String,
    },
    /// Éditeur de budget : générer l'année cible par duplication de la
    /// source (pour cent ±, arrondi au pas).
    GenererAnnee {
        source: i16,
        cible: i16,
        pourcent: rust_decimal::Decimal,
        pas: rust_decimal::Decimal,
    },
    /// Écran Git : charger le statut / diff résumé / historique.
    GitStatut,
    /// Écran Git : charger les données, éventuellement commiter.
    ///
    /// `message = Some` ⇒ indexer + commiter (après validation du ledger —
    /// git2 n'exécute pas les hooks, cf. ADR-002) ; `None` ⇒ lecture seule.
    GitCommit {
        /// Message de commit.
        message: String,
    },
    /// Import bancaire : lancer `rledger extract` sur un fichier source
    /// avec un profil nommé → retourne les transactions extraites pour
    /// aperçu (preview) avant confirmation.
    Importer {
        /// Chemin du fichier source (CSV/OFX).
        fichier_source: PathBuf,
        /// Nom du profil dans importers.toml (ex: "bnp-csv").
        profil_name: String,
        /// Surcharge optionnelle du compte cible (sinon celui du profil).
        compte_cible_override: Option<String>,
        /// Surcharge optionnelle de la devise (sinon celle du profil).
        currency_override: Option<String>,
        /// Utiliser `--existing` pour détecter les doublons (fichier ledger).
        detecter_doublons: bool,
        /// Utiliser `--suggest-categories` pour catégorisation ML (nécessite --existing).
        suggérer_catégories: bool,
    },
    /// Import bancaire : écrire les transactions confirmées (après preview).
    /// Réutilise le writer transactionnel existant (append_transaction).
    ImporterEcrire {
        /// Transactions à écrire (converties en Brouillon).
        transactions: Vec<Brouillon>,
    },
    /// Épargne / Allocations : charger la vue des allocations.
    LoadAllocations,
    /// Épargne / Allocations : écrire/mettre à jour une enveloppe.
    WriteAllocation {
        date: NaiveDate,
        nom: String,
        montant: rust_decimal::Decimal,
    },
    /// Épargne / Allocations : supprimer physiquement une enveloppe.
    RemoveAllocation { nom: String },
}

/// Réponses du worker vers l'UI.
#[derive(Debug, Clone)]
pub enum LoadOutcome {
    /// Ledger chargé et validé, view-model prêt.
    Pret(Arc<UiData>),
    /// Échec de chargement (include manquant, fichier corrompu…) : l'état
    /// précédent reste affiché avec l'erreur.
    Echec(String),
    /// Écriture réussie → données fraîches + message (fichier cible).
    Ecrit {
        donnees: Arc<UiData>,
        message: String,
    },
    /// Écriture budgétaire réussie : données fraîches + message, sans
    /// changer d'écran (contrairement à [`LoadOutcome::Ecrit`] qui rebascula
    /// sur le journal).
    EcritBudget {
        donnees: Arc<UiData>,
        message: String,
    },
    /// Écriture refusée (validation locale ou pré-vérification) : le ledger
    /// est inchangé, un message lisible accompagne le refus.
    Refuse(String),
    /// Données git chargées (écran Git) + flash (témoin de succès/erreur).
    Git {
        donnees: GitDonnees,
        /// Message flash : `Some((texte, est_erreur))`.
        message: Option<(String, bool)>,
    },
    /// Import bancaire : transactions extraites pour aperçu (preview).
    /// L'UI les affiche dans un tableau ; l'utilisateur confirme ou annule.
    Importe {
        transactions: Vec<TransactionImportee>,
        /// Message récapitulatif (nb transactions, profil utilisé).
        message: String,
        /// Avertissements globaux (ex: lignes ignorées, comptes par défaut).
        avertissements: Vec<String>,
        /// Une entrée par transaction : déjà présente dans le ledger ?
        /// (décochée par défaut dans la preview).
        doublons: Vec<bool>,
    },
    /// Épargne / Allocations : vue complète prête pour l'onglet.
    Allocations {
        donnees: Arc<UiData>,
        message: String,
    },
}

/// Données de l'écran **Git** (chargées hors UI thread).
#[derive(Debug, Clone, Default)]
pub struct GitDonnees {
    /// Le dépôt git englobe-t-il le ledger ? (`false` → écran informatif.)
    pub disponible: bool,
    /// Fichiers modifiés (index + arborescence).
    pub fichiers: Vec<rpa_git::FichierStatut>,
    /// Résumé du diff HEAD → index + arborescence.
    pub resume: rpa_git::ResumeDiff,
    /// Historique des commits touchant le ledger.
    pub historique: Vec<rpa_git::CommitInfo>,
    /// Message de commit suggéré (mois des transactions modifiées).
    pub message_suggere: String,
}

/// Délai de « settle » avant rechargement après un événement du watcher :
/// les éditeurs (et nos propres écritures atomiques) génèrent plusieurs
/// événements rapprochés.
const DEBOUNCE: Duration = Duration::from_millis(250);

/// Démarre le worker. Il charge immédiatement puis boucle sur les commandes.
/// Le récepteur des résultats est retourné pour l'UI.
///
/// La boucle UI (ratatui) redessine à chaque itération : le worker n'a pas
/// besoin de demander un repaint explicite.
pub fn demarrer(main: PathBuf) -> (Sender<Command>, Receiver<LoadOutcome>) {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Command>();
    let (out_tx, out_rx) = std::sync::mpsc::channel::<LoadOutcome>();
    // Le worker peut remettre des commandes en file (drain du debounce) —
    // il lui faut son propre émetteur vers le canal des commandes.
    let remise_en_file = cmd_tx.clone();

    thread::spawn(move || {
        // Premier chargement : la GUI a quelque chose à montrer tout de suite.
        send_sans_panique(&out_tx, charger(&main), "chargement initial");

        while let Ok(commande) = cmd_rx.recv() {
            match commande {
                Command::Reload => {
                    // Debounce : écrête la rafale d'événements du watcher
                    // SANS jeter les commandes utilisateur — une mutation
                    // (écriture, édition, suppression…) arrivée pendant la
                    // rafale est remise en fin de file et traitée dans
                    // l'ordre, avec son propre résultat. (Régression
                    // corrigée : le drain d'origine aspirait TOUTES les
                    // commandes en attente, écritures comprises.)
                    let mut conservees: Vec<Command> = Vec::new();
                    while let Ok(cmd) = cmd_rx.try_recv() {
                        if !matches!(cmd, Command::Reload) {
                            conservees.push(cmd);
                        }
                    }
                    thread::sleep(DEBOUNCE);
                    while let Ok(cmd) = cmd_rx.try_recv() {
                        if !matches!(cmd, Command::Reload) {
                            conservees.push(cmd);
                        }
                    }
                    for cmd in conservees {
                        // Remise en file : le rechargement ci-dessous part
                        // d'abord ; ces commandes seront ensuite traitées
                        // dans l'ordre, chacune avec son propre résultat.
                        send_sans_panique(&remise_en_file, cmd, "remise en file commande debounce");
                    }

                    send_sans_panique(&out_tx, charger(&main), "chargement apres debounce");
                }
                Command::Ecrire(brouillon) => {
                    send_sans_panique(&out_tx, ecrire(&main, &brouillon), "ecriture transaction");
                }
                Command::Modifier {
                    index,
                    empreinte,
                    brouillon,
                } => {
                    send_sans_panique(
                        &out_tx,
                        modifier(&main, index, &empreinte, &brouillon),
                        "modification transaction",
                    );
                }
                Command::Supprimer { index, empreinte } => {
                    send_sans_panique(
                        &out_tx,
                        supprimer(&main, index, &empreinte),
                        "suppression transaction",
                    );
                }
                Command::CelluleBudget {
                    annee,
                    date,
                    compte,
                    devise,
                    montant,
                } => {
                    send_sans_panique(
                        &out_tx,
                        cellule_budget(&main, annee, date, &compte, &devise, montant),
                        "cellule budget",
                    );
                }
                Command::CommentaireBudget {
                    annee,
                    compte,
                    texte,
                } => {
                    send_sans_panique(
                        &out_tx,
                        commentaire_budget(&main, annee, &compte, &texte),
                        "commentaire budget",
                    );
                }
                Command::GenererAnnee {
                    source,
                    cible,
                    pourcent,
                    pas,
                } => {
                    send_sans_panique(
                        &out_tx,
                        generer_annee(&main, source, cible, pourcent, pas),
                        "generation annee",
                    );
                }
                Command::GitStatut => {
                    send_sans_panique(&out_tx, git_resultat(&main, None), "statut git");
                }
                Command::GitCommit { message } => {
                    send_sans_panique(&out_tx, git_resultat(&main, Some(&message)), "commit git");
                }
                Command::Importer {
                    fichier_source,
                    profil_name,
                    compte_cible_override,
                    currency_override,
                    detecter_doublons,
                    suggérer_catégories,
                } => {
                    send_sans_panique(
                        &out_tx,
                        importer(
                            &main,
                            &fichier_source,
                            &profil_name,
                            compte_cible_override.as_deref(),
                            currency_override.as_deref(),
                            detecter_doublons,
                            suggérer_catégories,
                        ),
                        "import bancaire",
                    );
                }
                Command::ImporterEcrire { transactions } => {
                    send_sans_panique(
                        &out_tx,
                        importer_ecrire(&main, transactions),
                        "ecriture import bancaire",
                    );
                }
                Command::LoadAllocations => {
                    send_sans_panique(&out_tx, load_allocations(&main), "chargement allocations");
                }
                Command::WriteAllocation { date, nom, montant } => {
                    send_sans_panique(
                        &out_tx,
                        write_allocation(&main, date, &nom, montant),
                        "ecriture allocation",
                    );
                }
                Command::RemoveAllocation { nom } => {
                    send_sans_panique(
                        &out_tx,
                        remove_allocation(&main, &nom),
                        "suppression allocation",
                    );
                }
            }
        }
        // Canal des commandes fermé (fermeture de l'app) : arrêt.
    });

    (cmd_tx, out_rx)
}

fn charger(main: &Path) -> LoadOutcome {
    let snapshot = rpa_core::Snapshot::load(main);
    match snapshot {
        Ok(snapshot) => match viewmodel::build(&snapshot, aujourd_hui()) {
            Ok(data) => LoadOutcome::Pret(Arc::new(data)),
            Err(e) => LoadOutcome::Echec(e),
        },
        Err(e) => LoadOutcome::Echec(e.to_string()),
    }
}

fn ecrire(main: &Path, brouillon: &Brouillon) -> LoadOutcome {
    let transaction = match brouillon.vers_transaction() {
        Ok(transaction) => transaction,
        Err(erreurs) => return LoadOutcome::Refuse(erreurs.join(" · ")),
    };
    let date = transaction.date;
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    match rpa_core::append_transaction(&snapshot, &transaction) {
        Ok(nouveau) => match donnees_fraiches(&nouveau) {
            Ok(donnees) => LoadOutcome::Ecrit {
                donnees,
                message: format!(
                    "écrite dans {}",
                    rpa_core::monthly_file(main, date).display()
                ),
            },
            Err(e) => LoadOutcome::Echec(e),
        },
        Err(e) => LoadOutcome::Refuse(format!("écriture refusée : {e}")),
    }
}

fn modifier(
    main: &Path,
    index: usize,
    empreinte: &Empreinte,
    brouillon: &Brouillon,
) -> LoadOutcome {
    let transaction = match brouillon.vers_transaction() {
        Ok(transaction) => transaction,
        Err(erreurs) => return LoadOutcome::Refuse(erreurs.join(" · ")),
    };
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    // L'index vient d'un snapshot antérieur : relocalisation par empreinte
    // (date + tiers + libellé), sinon refus — jamais la mauvaise ligne.
    let index_actuel = match localiser(&snapshot, index, empreinte) {
        Ok(index) => index,
        Err(e) => return LoadOutcome::Refuse(e),
    };
    match rpa_core::replace_transaction(&snapshot, index_actuel, &transaction) {
        Ok(nouveau) => match donnees_fraiches(&nouveau) {
            Ok(donnees) => LoadOutcome::Ecrit {
                donnees,
                message: format!(
                    "modifiée dans {}",
                    rpa_core::monthly_file(main, transaction.date).display()
                ),
            },
            Err(e) => LoadOutcome::Echec(e),
        },
        Err(e) => LoadOutcome::Refuse(format!("modification refusée : {e}")),
    }
}

fn supprimer(main: &Path, index: usize, empreinte: &Empreinte) -> LoadOutcome {
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    let index_actuel = match localiser(&snapshot, index, empreinte) {
        Ok(index) => index,
        Err(e) => return LoadOutcome::Refuse(e),
    };
    match rpa_core::remove_transaction(&snapshot, index_actuel) {
        Ok(nouveau) => match donnees_fraiches(&nouveau) {
            Ok(donnees) => LoadOutcome::Ecrit {
                donnees,
                message: "transaction supprimée".to_string(),
            },
            Err(e) => LoadOutcome::Echec(e),
        },
        Err(e) => LoadOutcome::Refuse(format!("suppression refusée : {e}")),
    }
}

/// Relocalise une transaction après un rechargement : l'index d'origine est
/// accepté s'il pointe toujours sur la même empreinte (date + tiers +
/// libellé) ; sinon recherche dans tout le ledger ; sinon erreur lisible.
pub fn localiser(
    snapshot: &rpa_core::Snapshot,
    index: usize,
    empreinte: &Empreinte,
) -> Result<usize, String> {
    let correspond = |directive: &Directive| match directive {
        Directive::Transaction(t) => {
            t.date == empreinte.date
                && t.payee.as_ref().map_or(empreinte.tiers.is_none(), |p| {
                    Some(p.as_str().to_string()) == empreinte.tiers
                })
                && t.narration.as_str() == empreinte.libelle
                && match empreinte.montant {
                    // Quand le montant est connu, il discrimine les jumelles.
                    // Même logique de montant que LigneJournal (absolu du
                    // plus grand posting) pour que la comparaison soit
                    // cohérente avec l'affichage du journal.
                    Some(m) => t.postings.iter().any(|p| {
                        matches!(
                            &p.units,
                            Some(IncompleteAmount::Complete(a))
                                if a.number.abs() == m
                        )
                    }),
                    None => true, // rétro-compatible : critère ignoré
                }
        }
        _ => false,
    };
    if let Some(entree) = snapshot.entries().get(index)
        && correspond(&entree.value)
    {
        return Ok(index);
    }
    snapshot
        .entries()
        .iter()
        .position(|entree| correspond(&entree.value))
        .ok_or_else(|| {
            format!(
                "la transaction du {} ({:?}) n'est plus trouvée — le ledger a \
                 peut-être changé : rechargez",
                empreinte.date, empreinte.libelle
            )
        })
}

/// Édition d'une cellule budgétaire (writer chirurgical du jalon 3).
fn cellule_budget(
    main: &Path,
    annee: i16,
    date: NaiveDate,
    compte: &str,
    devise: &str,
    montant: rust_decimal::Decimal,
) -> LoadOutcome {
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    match rpa_budget::writer::set_cell(&snapshot, annee, date, compte, devise, montant) {
        Ok(nouveau) => match donnees_fraiches(&nouveau) {
            Ok(donnees) => LoadOutcome::EcritBudget {
                donnees,
                message: format!("budget {compte} ({devise}) — {date} : {montant}"),
            },
            Err(e) => LoadOutcome::Echec(e),
        },
        Err(e) => LoadOutcome::Refuse(format!("budget refusé : {e}")),
    }
}

/// Commentaire d'une ligne budgétaire : écriture dans le ledger (ligne `;`
/// au-dessus de la première directive du compte), puis rechargement.
fn commentaire_budget(main: &Path, annee: i16, compte: &str, texte: &str) -> LoadOutcome {
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    match rpa_budget::writer::set_comment(&snapshot, annee, compte, texte) {
        Ok(nouveau) => match donnees_fraiches(&nouveau) {
            Ok(donnees) => {
                let message = if texte.trim().is_empty() {
                    format!("commentaire retiré — {compte} ({annee})")
                } else {
                    format!("commentaire enregistré — {compte} ({annee})")
                };
                LoadOutcome::EcritBudget { donnees, message }
            }
            Err(e) => LoadOutcome::Echec(e),
        },
        Err(e) => LoadOutcome::Refuse(format!("commentaire refusé : {e}")),
    }
}

/// Charge la vue des allocations (onglet Épargne / Allocations).
fn load_allocations(main: &Path) -> LoadOutcome {
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    // Construire l'AllocationsView et l'injecter dans UiData
    let allocations_view = match rpa_core::build_allocations_view(&snapshot) {
        Ok(view) => view,
        Err(e) => return LoadOutcome::Echec(format!("allocations : {e}")),
    };
    match viewmodel::build_with_allocations(&snapshot, aujourd_hui(), allocations_view) {
        Ok(data) => LoadOutcome::Allocations {
            donnees: Arc::new(data),
            message: "allocations chargées".to_string(),
        },
        Err(e) => LoadOutcome::Echec(e),
    }
}

/// Écrit/met à jour une allocation (enveloppe).
fn write_allocation(
    main: &Path,
    date: NaiveDate,
    nom: &str,
    montant: rust_decimal::Decimal,
) -> LoadOutcome {
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    match rpa_core::write_allocation(&snapshot, date, nom, montant) {
        Ok(nouveau) => {
            // Recharger avec la nouvelle vue allocations
            let allocations_view = match rpa_core::build_allocations_view(&nouveau) {
                Ok(view) => view,
                Err(e) => return LoadOutcome::Echec(format!("allocations : {e}")),
            };
            match viewmodel::build_with_allocations(&nouveau, aujourd_hui(), allocations_view) {
                Ok(data) => LoadOutcome::Allocations {
                    donnees: Arc::new(data),
                    message: format!("allocation «{nom}» : {montant}"),
                },
                Err(e) => LoadOutcome::Echec(e),
            }
        }
        Err(e) => LoadOutcome::Refuse(format!("allocation refusée : {e}")),
    }
}

/// Supprime physiquement une allocation (enveloppe).
fn remove_allocation(main: &Path, nom: &str) -> LoadOutcome {
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    match rpa_core::remove_allocation(&snapshot, nom) {
        Ok(nouveau) => {
            // Recharger avec la nouvelle vue allocations
            let allocations_view = match rpa_core::build_allocations_view(&nouveau) {
                Ok(view) => view,
                Err(e) => return LoadOutcome::Echec(format!("allocations : {e}")),
            };
            match viewmodel::build_with_allocations(&nouveau, aujourd_hui(), allocations_view) {
                Ok(data) => LoadOutcome::Allocations {
                    donnees: Arc::new(data),
                    message: format!("allocation «{nom}» supprimée"),
                },
                Err(e) => LoadOutcome::Echec(e),
            }
        }
        Err(e) => LoadOutcome::Refuse(format!("suppression allocation refusée : {e}")),
    }
}

/// Génération d'une année budgétaire : duplication ± % puis écriture
/// (fichier + include, refus d'écrasement — jalon 3).
fn generer_annee(
    main: &Path,
    source: i16,
    cible: i16,
    pourcent: rust_decimal::Decimal,
    pas: rust_decimal::Decimal,
) -> LoadOutcome {
    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(snapshot) => snapshot,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };
    let directives = rpa_budget::duplicate_year(
        &snapshot
            .entries()
            .iter()
            .map(|e| e.value.clone())
            .collect::<Vec<_>>(),
        source,
        cible,
        pourcent,
        pas,
    );
    let dupliquees = match directives {
        Ok(dupliquees) => dupliquees,
        Err(e) => return LoadOutcome::Refuse(format!("génération refusée : {e}")),
    };
    let nombre_postes = dupliquees.len();
    match rpa_budget::writer::write_year(&snapshot, cible, &dupliquees) {
        Ok(nouveau) => match donnees_fraiches(&nouveau) {
            Ok(donnees) => LoadOutcome::EcritBudget {
                donnees,
                message: format!("année {cible} générée ({nombre_postes} postes)"),
            },
            Err(e) => LoadOutcome::Echec(e),
        },
        Err(e) => LoadOutcome::Refuse(format!("génération refusée : {e}")),
    }
}

/// Écran Git : charger les données, et si `message` est fourni, **valider
/// le ledger → indexer → commiter** puis renvoyer les données fraîches.
///
/// Validation avant commit côté app : git2 (libgit2) n'exécute pas les
/// hooks pre-commit — cf. ADR-002 — donc l'écran refuse de commiter si le
/// ledger ne se charge pas sans erreur.
fn git_resultat(main: &Path, message: Option<&str>) -> LoadOutcome {
    let repo = match rpa_git::decouvrir(main) {
        Ok(repo) => repo,
        Err(e) => {
            return LoadOutcome::Git {
                donnees: GitDonnees::default(),
                message: Some((e.to_string(), true)),
            };
        }
    };

    if let Some(message) = message {
        // Toute la séquence validation → indexation → commit tient le verrou
        // d'écriture du ledger : une écriture concurrente ne peut pas être
        // indexée sans avoir été validée par le writer qui la produit.
        let resultat = rpa_core::writer::sous_verrou_ecriture(main, || {
            // 1. Rien à commiter ? Un conflit de fusion non résolu bloque le
            //    commit (libgit2 refuserait, avec un motif moins lisible).
            match rpa_git::statut(&repo) {
                Ok(statuts) => {
                    if statuts.is_empty() {
                        return LoadOutcome::Refuse(
                            "rien à commiter — aucun fichier modifié".to_string(),
                        );
                    }
                    let conflits: Vec<&str> = statuts
                        .iter()
                        .filter(|f| f.etats.contains(&rpa_git::EtatFichier::Conflit))
                        .map(|f| f.chemin.as_str())
                        .collect();
                    if !conflits.is_empty() {
                        return LoadOutcome::Refuse(format!(
                            "conflit non résolu — commitez après résolution : {}",
                            conflits.join(", ")
                        ));
                    }
                }
                Err(e) => {
                    return LoadOutcome::Git {
                        donnees: GitDonnees::default(),
                        message: Some((e.to_string(), true)),
                    };
                }
            }
            // 2. Validation du ledger (comme le hook pre-commit, mais côté app).
            //    Un ledger qui *se charge* mais dont la validation échoue
            //    (assertion fausse, compte jamais ouvert) reste invalide : le
            //    commit doit être refusé, pas seulement l'échec de chargement.
            let snapshot = match rpa_core::Snapshot::load(main) {
                Ok(snapshot) => snapshot,
                Err(e) => {
                    return LoadOutcome::Refuse(format!(
                        "ledger invalide — commit refusé : {e}  |  corrigez avant de commiter"
                    ));
                }
            };
            if !snapshot.is_valid() {
                let details = snapshot
                    .errors()
                    .iter()
                    .take(5)
                    .map(|e| format!("[{}] {}", e.code, e.message))
                    .collect::<Vec<_>>()
                    .join(" | ");
                return LoadOutcome::Refuse(format!(
                    "ledger invalide — commit refusé : {details}  |  corrigez avant de commiter"
                ));
            }
            // 3. Index + commit.
            if let Err(e) = rpa_git::tout_indexer(&repo) {
                return LoadOutcome::Git {
                    donnees: GitDonnees::default(),
                    message: Some((e.to_string(), true)),
                };
            }
            match rpa_git::commit(&repo, message) {
                Ok(oid) => match git_donnees(&repo, main) {
                    Ok(donnees) => LoadOutcome::Git {
                        donnees,
                        message: Some((format!("commité {oid}"), false)),
                    },
                    Err(e) => LoadOutcome::Git {
                        donnees: GitDonnees::default(),
                        message: Some((e.to_string(), true)),
                    },
                },
                Err(e) => LoadOutcome::Git {
                    donnees: GitDonnees::default(),
                    message: Some((e.to_string(), true)),
                },
            }
        });
        return match resultat {
            Ok(outcome) => outcome,
            Err(e) => {
                LoadOutcome::Refuse(format!("commit refusé — verrou d'écriture du ledger : {e}"))
            }
        };
    }

    // Sans message = simple lecture du statut (le déclencheur de l'écran).
    match git_donnees(&repo, main) {
        Ok(donnees) => LoadOutcome::Git {
            donnees,
            message: None,
        },
        Err(e) => LoadOutcome::Git {
            donnees: GitDonnees::default(),
            message: Some((e, true)),
        },
    }
}

/// Assemble les données git (statut + diff résumé + historique filtré sur
/// les chemins du ledger résolu, jamais un répertoire supposé).
fn git_donnees(repo: &rpa_git::Repository, main: &Path) -> Result<GitDonnees, String> {
    let fichiers = rpa_git::statut(repo).map_err(|e| e.to_string())?;
    let message_suggere = rpa_git::suggere_message(&fichiers);
    let resume = rpa_git::resume_diff(repo).map_err(|e| e.to_string())?;
    let chemins = rpa_git::chemins_ledger(repo, main);
    let historique = rpa_git::historique(repo, &chemins, 20).map_err(|e| e.to_string())?;
    Ok(GitDonnees {
        disponible: true,
        fichiers,
        resume,
        historique,
        message_suggere,
    })
}

/// View-model sur le snapshot **frais** post-écriture. Le writer a déjà
/// revalidé le ledger : un échec ici est un bug défensif (→ `Echec`).
pub fn donnees_fraiches(snapshot: &rpa_core::Snapshot) -> Result<Arc<UiData>, String> {
    viewmodel::build(snapshot, aujourd_hui()).map(Arc::new)
}

/// Surveille le répertoire du ledger (récursif) et demande un rechargement à
/// chaque événement (le worker débonce). Le watcher retourné doit rester
/// vivant : le détruire arrête la surveillance.
///
/// # Panics
/// Panique si le répertoire du ledger *existe* mais est inobservable
/// (sandbox, répertoire protégé) : sans surveillance possible, mieux vaut
/// s'arrêter tôt. En revanche, si le répertoire n'existe pas encore (ledger
/// configuré mais absent au démarrage — ex. chemin fantôme, disque démonté),
/// cette fonction dégrade élégamment : pas de surveillance, la GUI démarre
/// quand même avec sa bannière d'échec de chargement et « Recharger ».
pub fn demarrer_watcher(main: &Path, cmd_tx: Sender<Command>) -> notify::RecommendedWatcher {
    use notify::Watcher as _;

    let dossier = main
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut watcher =
        notify::recommended_watcher(move |resultat: Result<notify::Event, notify::Error>| {
            if resultat.is_ok() {
                // Toute modification du ledger → rechargement (déboncé côté worker).
                send_sans_panique(&cmd_tx, Command::Reload, "reload watcher");
            }
        })
        .expect("watcher du ledger");
    if dossier.exists() {
        watcher
            .watch(&dossier, notify::RecursiveMode::Recursive)
            .expect("surveillance du répertoire ledger");
    } else {
        // Rétablissement possible : le watcher n'est pas lancé ; si le
        // dossier apparaît ensuite, le watcher ne le verra pas — le bouton
        // « Recharger » fait le job (l'échec au premier chargement est
        // déjà en bannière).
        eprintln!(
            "⚠ surveillance désactivée (répertoire absent) : {}",
            dossier.display()
        );
    }
    watcher
}

/// Date du jour (injectée dans le view-model pour la testabilité).
#[must_use]
pub fn aujourd_hui() -> NaiveDate {
    jiff::ZonedDateTime::now().date()
}

/// Import bancaire : lance `rledger extract` et parse la sortie beancount.
/// Retourne les transactions extraites pour preview (LoadOutcome::Importe).
fn importer(
    main: &Path,
    fichier_source: &Path,
    profil_name: &str,
    compte_cible_override: Option<&str>,
    currency_override: Option<&str>,
    detecter_doublons: bool,
    suggérer_catégories: bool,
) -> LoadOutcome {
    // 1. Résoudre le fichier importers.toml pour ce ledger
    let (config, resolution) = rpa_core::charger_importers_pour_ledger(main);
    let config_path = match resolution.chemin {
        Some(p) => p,
        None => {
            return LoadOutcome::Refuse(
                "aucun importers.toml trouvé (racine du ledger ni ~/.config/RustPersonnalAccounting/)".to_string(),
            );
        }
    };

    // 2. Trouver le profil demandé
    let profil = match config.importers.iter().find(|p| p.name == profil_name) {
        Some(p) => p,
        None => {
            return LoadOutcome::Refuse(format!(
                "profil '{}' introuvable dans {}",
                profil_name,
                config_path.display()
            ));
        }
    };

    // 3. Construire la commande rledger extract. `--profile` ne sélectionne
    //    le profil que si le nom du fichier correspond à un motif : avec un
    //    relevé quelconque, seul `--importer` retient le profil demandé.
    let mut cmd = tokio::process::Command::new("rledger");
    cmd.arg("extract")
        .arg("--config")
        .arg(&config_path)
        .arg("--importer")
        .arg(profil_name)
        .arg(fichier_source);

    // Surcharges optionnelles
    if let Some(compte) = compte_cible_override {
        cmd.arg("--account").arg(compte);
    }
    if let Some(currency) = currency_override {
        cmd.arg("--currency").arg(currency);
    }

    // Détection doublons : --existing <ledger_file>
    if detecter_doublons {
        cmd.arg("--existing").arg(main);
    }

    // Suggestion catégories ML : --suggest-categories (nécessite --existing)
    if suggérer_catégories {
        if !detecter_doublons {
            return LoadOutcome::Refuse(
                "--suggest-categories nécessite --existing (détection doublons activée)"
                    .to_string(),
            );
        }
        cmd.arg("--suggest-categories");
    }

    // 4. Exécuter (bloquant via block_on sur un runtime tokio minimal)
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => return LoadOutcome::Echec(format!("échec création runtime tokio : {e}")),
    };
    // Le processus doit être lancé *dans* le runtime : `cmd.output()` crée
    // immédiatement le processus et panique sans réacteur Tokio.
    let output = rt.block_on(async { cmd.output().await });

    let output = match output {
        Ok(o) => o,
        Err(e) => return LoadOutcome::Echec(format!("échec exécution rledger extract : {e}")),
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return LoadOutcome::Refuse(format!("rledger extract a échoué : {stderr}"));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // 5. Parser la sortie beancount
    match parser_sortie_beancount(&stdout, profil) {
        Ok((transactions, mut avertissements)) => {
            // Capturer infos depuis stderr (doublons filtrés, suggestions ML)
            if detecter_doublons
                && let Some(nb) = extraire_nb_doublons_filtres(&stderr)
                && nb > 0
            {
                avertissements.push(format!("{} doublon(s) filtré(s) par --existing", nb));
            }
            if suggérer_catégories && let Some((recat, total)) = extraire_ml_suggestions(&stderr)
            {
                avertissements.push(format!(
                    "ML : {}/{} transaction(s) re-catégorisée(s)",
                    recat, total
                ));
            }

            let doublons = marquer_doublons(main, &transactions);
            let nb_doublons = doublons.iter().filter(|d| **d).count();
            if nb_doublons > 0 {
                avertissements.push(format!(
                    "{nb_doublons} ligne(s) déjà présente(s) dans le ledger — décochée(s)"
                ));
            }
            let message = format!(
                "{} transaction(s) extraite(s) via profil '{}'",
                transactions.len(),
                profil_name
            );
            LoadOutcome::Importe {
                transactions,
                message,
                avertissements,
                doublons,
            }
        }
        Err(e) => LoadOutcome::Echec(format!("échec parsing sortie rledger : {e}")),
    }
}

/// Extrait le nombre de doublons filtrés depuis stderr.
/// Format attendu : "Filtered 1 duplicate transaction(s)"
fn extraire_nb_doublons_filtres(stderr: &str) -> Option<usize> {
    for ligne in stderr.lines() {
        if let Some(rest) = ligne.strip_prefix("Filtered ")
            && let Some(nb_str) = rest.strip_suffix(" duplicate transaction(s)")
        {
            return nb_str.trim().parse().ok();
        }
    }
    None
}

/// Extrait les stats de suggestions ML depuis stderr.
/// Format attendu : "ML suggestions: re-categorized 0/1 fallback transaction(s)"
fn extraire_ml_suggestions(stderr: &str) -> Option<(usize, usize)> {
    for ligne in stderr.lines() {
        if let Some(rest) = ligne.strip_prefix("ML suggestions: re-categorized ")
            && let Some((recat_str, total_str)) = rest.split_once("/")
        {
            let recat = recat_str.trim().parse().ok()?;
            let total = total_str
                .strip_suffix(" fallback transaction(s)")
                .unwrap_or(total_str)
                .trim()
                .parse()
                .ok()?;
            return Some((recat, total));
        }
    }
    None
}

/// Écrit les transactions importées confirmées (après preview).
/// Réutilise append_transaction pour chaque transaction.
fn importer_ecrire(main: &Path, transactions: Vec<Brouillon>) -> LoadOutcome {
    if transactions.is_empty() {
        return LoadOutcome::Refuse("aucune transaction à écrire".to_string());
    }

    let snapshot = match rpa_core::Snapshot::load(main) {
        Ok(s) => s,
        Err(e) => return LoadOutcome::Echec(e.to_string()),
    };

    // 1. Validation de forme de **tous** les brouillons avant la moindre
    //    écriture : un refus ne doit pas laisser un relevé à moitié écrit.
    let mut a_ecrire = Vec::with_capacity(transactions.len());
    for (indice, brouillon) in transactions.iter().enumerate() {
        match brouillon.vers_transaction() {
            Ok(transaction) => a_ecrire.push(transaction),
            Err(erreurs) => {
                return LoadOutcome::Refuse(format!(
                    "ligne {} : validation forme échouée : {}",
                    indice + 1,
                    erreurs.join(" · ")
                ));
            }
        }
    }

    // 2. Une seule mutation pour tout le relevé (verrou, pré-vérification,
    //    écritures atomiques, revalidation) : tout-ou-rien.
    let nouveau = match rpa_core::append_transactions(&snapshot, &a_ecrire) {
        Ok(nouveau) => nouveau,
        Err(e) => {
            return LoadOutcome::Refuse(format!("écriture refusée (ledger inchangé) : {e}"));
        }
    };

    let mut fichiers_cibles: Vec<PathBuf> = a_ecrire
        .iter()
        .map(|t| rpa_core::monthly_file(&snapshot.main, t.date))
        .collect();
    fichiers_cibles.sort();
    fichiers_cibles.dedup();

    match donnees_fraiches(&nouveau) {
        Ok(donnees) => {
            let message = if fichiers_cibles.len() == 1 {
                format!("écrite dans {}", fichiers_cibles[0].display())
            } else {
                format!(
                    "{} transactions écrites dans {} fichiers mensuels",
                    a_ecrire.len(),
                    fichiers_cibles.len()
                )
            };
            LoadOutcome::Ecrit { donnees, message }
        }
        Err(e) => LoadOutcome::Echec(e),
    }
}

/// Parse la sortie texte beancount de `rledger extract` en `TransactionImportee`.
/// Format attendu (exemple) :
/// ```text
/// 2024-01-15 * "Supermarket"
///   Assets:Test   -45.67 EUR
///   Expenses:Unknown
/// 2024-01-16 * "Salary"
///   Assets:Test  2500.00 EUR
///   Income:Unknown
/// ```
/// Un posting lu dans la sortie d'extraction. `rledger extract` élide le
/// montant de la contrepartie (`  Expenses:Unknown`) : la ligne doit être
/// conservée, sinon le brouillon perd sa catégorie et n'est plus équilibré.
enum PostingLu {
    /// Compte, montant signé et devise.
    Complet(String, Decimal, String),
    /// Compte d'un posting sans montant (contrepartie élidée).
    Elide(String),
}

pub fn parser_sortie_beancount(
    sortie: &str,
    profil: &ImporterProfile,
) -> Result<(Vec<TransactionImportee>, Vec<String>), String> {
    let mut transactions = Vec::new();
    let mut avertissements = Vec::new();
    let mut lignes = sortie.lines().peekable();

    // Détecter le compte cible par défaut du profil
    let compte_cible_defaut = &profil.account;

    while lignes.peek().is_some() {
        // Ignorer lignes vides et ligne de résumé finale
        let ligne = match lignes.next() {
            Some(l) => l.trim(),
            None => break,
        };
        if ligne.is_empty() || ligne.starts_with("Extracted ") {
            continue;
        }

        // Ligne d'en-tête : date flag "tiers" "libellé" (ou une seule chaîne)
        // Ex: 2024-01-15 * "Supermarket" "CB SUPERMARKET"
        let Entete {
            date,
            flag,
            tiers: tiers_entete,
            libelle: narration,
            liens,
        } = match parser_ligne_entete(ligne) {
            Ok(v) => v,
            Err(e) => {
                avertissements.push(format!("ligne d'en-tête invalide ignorée : {e}"));
                continue;
            }
        };

        // Parser les postings (lignes indentées suivantes)
        let mut postings: Vec<(String, Decimal, String)> = Vec::new();
        let mut elides: Vec<String> = Vec::new();
        while let Some(&next) = lignes.peek() {
            let trimmed = next.trim_start();
            if trimmed.is_empty() || !next.starts_with("  ") && !next.starts_with('\t') {
                break; // Fin de cette transaction
            }
            lignes.next(); // Consommer
            if ligne_non_posting(trimmed) {
                continue; // commentaire ou métadonnée : ce n'est pas un posting
            }
            match parser_posting(trimmed) {
                Some(PostingLu::Complet(compte, montant, devise)) => {
                    postings.push((compte, montant, devise));
                }
                Some(PostingLu::Elide(compte)) => elides.push(compte),
                None => avertissements.push(format!("posting ignoré : {trimmed}")),
            }
        }

        // Contrepartie élidée : elle reçoit l'opposé de la somme des montants
        // réels. Plusieurs postings élidés ou plusieurs devises rendent la
        // répartition indéterminée : la transaction est signalée, pas devinée.
        if !elides.is_empty() {
            let devises: std::collections::BTreeSet<&str> =
                postings.iter().map(|(_, _, d)| d.as_str()).collect();
            if elides.len() == 1 && devises.len() == 1 {
                let somme: Decimal = postings.iter().map(|(_, montant, _)| *montant).sum();
                let devise = devises.into_iter().next().unwrap_or("EUR").to_string();
                for compte in elides {
                    postings.push((compte, -somme, devise.clone()));
                }
            } else {
                avertissements.push(format!(
                    "transaction {date} ignorée : contrepartie sans montant et {} devise(s)",
                    devises.len()
                ));
                continue;
            }
        }

        if postings.is_empty() {
            avertissements.push(format!("transaction {} sans postings ignorée", date));
            continue;
        }

        // Déterminer le compte cible : premier posting dont le compte correspond
        // au profil, ou sinon le premier posting
        let compte_cible = postings
            .iter()
            .find(|(c, _, _)| c == compte_cible_defaut)
            .map(|(c, _, _)| c.clone())
            .unwrap_or_else(|| postings[0].0.clone());

        // Devise principale : devise du premier posting avec montant non nul
        let devise = postings
            .iter()
            .find(|(_, m, _)| !m.is_zero())
            .map(|(_, _, d)| d.clone())
            .unwrap_or_else(|| "EUR".to_string());

        // En-tête à deux chaînes : tiers puis libellé. Une seule chaîne garde
        // le repli « Tiers - Libellé » historique.
        let (tiers, libelle) = match tiers_entete {
            Some(tiers) => (Some(tiers), narration),
            None => extraire_tiers_libelle(&narration),
        };

        transactions.push(TransactionImportee {
            date,
            flag,
            tiers,
            libelle,
            tags: Vec::new(),
            liens,
            postings,
            compte_cible,
            devise,
            avertissements: Vec::new(),
        });
    }

    if transactions.is_empty() {
        avertissements.push("aucune transaction extraite".to_string());
    }

    Ok((transactions, avertissements))
}

/// En-tête d'une transaction extraite : date, flag, tiers, libellé et liens.
/// Le tiers vaut `None` quand l'en-tête ne porte qu'une chaîne ; les liens
/// sont ceux écrits après les chaînes (`^ofx-…` pour les relevés OFX).
struct Entete {
    date: NaiveDate,
    flag: char,
    tiers: Option<String>,
    libelle: String,
    liens: Vec<String>,
}

/// Parse une ligne d'en-tête beancount : `2024-01-15 * "Supermarket"`,
/// `2024-01-15 * "Tiers" "Libellé" ^ofx-123`.
fn parser_ligne_entete(ligne: &str) -> Result<Entete, String> {
    let mut mots = ligne.split_whitespace();
    let date_str = mots.next().ok_or("date manquante")?;
    let flag_str = mots.next().ok_or("flag manquant")?;
    // Texte après le flag : délimité par des positions, pour ne pas dépendre
    // du nombre d'espaces entre date, flag et chaînes.
    let apres_date = ligne
        .find(date_str)
        .map(|i| i + date_str.len())
        .unwrap_or(0);
    let queue = ligne[apres_date..].trim_start();
    let apres_flag = queue
        .find(flag_str)
        .map(|i| i + flag_str.len())
        .unwrap_or(0);
    let reste = queue[apres_flag..].trim();

    let date = NaiveDate::strptime("%Y-%m-%d", date_str)
        .map_err(|e| format!("date invalide {date_str}: {e}"))?;
    let flag = flag_str.chars().next().ok_or("flag vide")?;
    if flag != '*' && flag != '!' {
        return Err(format!("flag invalide : {flag}"));
    }

    let (chaines, liens) = jetons_entete(reste);
    let (tiers, libelle) = match chaines.len() {
        0 => (None, reste.to_string()),
        1 => (None, chaines[0].clone()),
        _ => (Some(chaines[0].clone()), chaines[1..].join(" ")),
    };
    Ok(Entete {
        date,
        flag,
        tiers,
        libelle,
        liens,
    })
}

/// Lit en un seul parcours les chaînes entre guillemets (échappement `\"`
/// respecté) et les liens `^…` d'un en-tête beancount : un `^` dans une chaîne
/// reste du texte, et un jeton hors chaîne n'est retenu comme lien que s'il est
/// préfixé par `^`. Le FITID du relevé arrive ainsi sous la forme `^ofx-…`.
fn jetons_entete(reste: &str) -> (Vec<String>, Vec<String>) {
    let mut chaines = Vec::new();
    let mut liens = Vec::new();
    let mut chaine = String::new();
    let mut mot = String::new();
    let mut dans_chaine = false;
    let mut echappe = false;
    for c in reste.chars() {
        if dans_chaine {
            if echappe {
                chaine.push(c);
                echappe = false;
            } else if c == '\\' {
                echappe = true;
            } else if c == '"' {
                chaines.push(std::mem::take(&mut chaine));
                dans_chaine = false;
            } else {
                chaine.push(c);
            }
        } else if c == '"' {
            dans_chaine = true;
            chaine.clear();
        } else if c.is_whitespace() {
            retenir_lien(&mut mot, &mut liens);
        } else {
            mot.push(c);
        }
    }
    retenir_lien(&mut mot, &mut liens);
    if dans_chaine {
        chaines.push(chaine);
    }
    (chaines, liens)
}

/// Retient un jeton hors chaîne comme lien s'il est préfixé par `^`, puis le
/// vide : le préfixe est retiré, un `^` seul n'est pas un lien.
fn retenir_lien(mot: &mut String, liens: &mut Vec<String>) {
    if let Some(lien) = mot.strip_prefix('^').filter(|lien| !lien.is_empty()) {
        liens.push(lien.to_string());
    }
    mot.clear();
}

/// Une ligne indentée qui n'est pas un posting : commentaire beancount (`; …`)
/// ou métadonnée (`clé: valeur`). Le moteur d'extraction n'en produit pas ;
/// les prendre pour un compte donnerait un posting nommé `;` ou `idon:`.
fn ligne_non_posting(ligne: &str) -> bool {
    ligne.starts_with(';')
        || ligne
            .split_whitespace()
            .next()
            .is_some_and(|jeton| jeton.len() > 1 && jeton.ends_with(':'))
}

/// Parse une ligne de posting : `  Assets:Test   -45.67 EUR` ou, montant
/// élidé, `  Expenses:Unknown`.
fn parser_posting(ligne: &str) -> Option<PostingLu> {
    let mut parts = ligne.split_whitespace();
    let compte = parts.next()?.to_string();
    let Some(montant_str) = parts.next() else {
        return Some(PostingLu::Elide(compte));
    };
    let devise = parts.next().unwrap_or("EUR").to_string();

    // Parser le montant (peut avoir un signe, virgule décimale tolérée)
    let montant = montant_str.replace(',', ".").parse::<Decimal>().ok()?;

    Some(PostingLu::Complet(compte, montant, devise))
}

/// Marque les transactions déjà présentes dans le ledger (même FITID, ou
/// même date et même posting significatif pour un relevé sans FITID) : au
/// réimport du même relevé, elles sont décochées par défaut et restent
/// visibles avec une marque.
fn marquer_doublons(main: &Path, transactions: &[TransactionImportee]) -> Vec<bool> {
    let Ok(snapshot) = rpa_core::Snapshot::load(main) else {
        return vec![false; transactions.len()];
    };
    // Clé complète : date, compte, montant, devise et libellé. Sans la devise
    // ni le libellé, deux achats identiques le même jour étaient confondus
    // avec un réimport (revue 0.2.2, M20).
    let mut existants: Vec<CleDoublon> = Vec::new();
    // FITID (liens `ofx-…`) déjà écrits : identifiant stable d'une écriture,
    // que la banque réécrive ou non le libellé du relevé.
    let mut fitids: BTreeSet<String> = BTreeSet::new();
    for entree in snapshot.entries() {
        let Directive::Transaction(t) = &entree.value else {
            continue;
        };
        for lien in t.links() {
            fitids.insert(lien.as_str().to_string());
        }
        for posting in &t.postings {
            if let Some(IncompleteAmount::Complete(a)) = &posting.value.units {
                existants.push((
                    t.date,
                    posting.value.account.as_str().to_string(),
                    a.number,
                    a.currency.as_str().to_string(),
                    t.narration.as_str().to_string(),
                ));
            }
        }
    }
    transactions
        .iter()
        .map(|t| est_doublon(&existants, &fitids, t))
        .collect()
}

/// Clé d'une écriture déjà présente : date, compte, montant, devise, libellé.
type CleDoublon = (NaiveDate, String, Decimal, String, String);

/// FITID porté par un brouillon : lien `ofx-…` du relevé, sans le `^`.
fn fitid_de(t: &TransactionImportee) -> Option<&str> {
    t.liens
        .iter()
        .map(String::as_str)
        .find(|lien| lien.starts_with("ofx-"))
}

fn est_doublon(
    existants: &[CleDoublon],
    fitids: &BTreeSet<String>,
    t: &TransactionImportee,
) -> bool {
    // Avec un FITID, ce seul lien fait foi : une reformulation du libellé ne
    // doit pas réinsérer une écriture, et deux achats à FITID distincts ne
    // sont pas jumeaux.
    if let Some(fitid) = fitid_de(t) {
        return fitids.contains(fitid);
    }
    let significatifs: Vec<&(String, Decimal, String)> =
        t.postings.iter().filter(|(_, m, _)| !m.is_zero()).collect();
    !significatifs.is_empty()
        && significatifs.iter().all(|(compte, montant, devise)| {
            existants.iter().any(|(date, c, m, d, libelle)| {
                *date == t.date
                    && c == compte
                    && m == montant
                    && d == devise
                    && libelle == &t.libelle
            })
        })
}

/// Extraction basique tiers/libellé depuis la narration.
/// Si narration contient " - ", on split (Tiers - Libellé).
fn extraire_tiers_libelle(narration: &str) -> (Option<String>, String) {
    if let Some(idx) = narration.find(" - ") {
        let tiers = narration[..idx].trim().to_string();
        let libelle = narration[idx + 3..].trim().to_string();
        (Some(tiers), libelle)
    } else {
        (None, narration.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lignes_non_posting_ignorees() {
        // Hors spec, garde-fou : le moteur n'émet ni commentaire ni métadonnée,
        // mais le parseur ne doit pas en faire des comptes.
        assert!(ligne_non_posting("; commentaire"));
        assert!(ligne_non_posting("idon: \"2026-0001\""));
        assert!(ligne_non_posting(";"));
        assert!(!ligne_non_posting("Expenses:Unknown"));
        assert!(!ligne_non_posting("Assets:Test   -45.67 EUR"));
    }

    #[test]
    fn doublons_distinguent_libelle_et_devise() {
        // spec: importer-releve/Détection des doublons/Deux achats identiques le même jour
        let date: NaiveDate = "2026-04-10".parse().expect("date");
        let existants: Vec<CleDoublon> = vec![
            (
                date,
                "Expenses:Divers".to_string(),
                Decimal::new(1000, 2),
                "EUR".to_string(),
                "Achat A".to_string(),
            ),
            (
                date,
                "Assets:Banque:CompteCourant".to_string(),
                Decimal::new(-1000, 2),
                "EUR".to_string(),
                "Achat A".to_string(),
            ),
        ];
        let mut t = TransactionImportee {
            date,
            flag: '*',
            tiers: None,
            libelle: "Achat B".to_string(),
            tags: Vec::new(),
            liens: Vec::new(),
            postings: vec![
                (
                    "Expenses:Divers".to_string(),
                    Decimal::new(1000, 2),
                    "EUR".to_string(),
                ),
                (
                    "Assets:Banque:CompteCourant".to_string(),
                    Decimal::new(-1000, 2),
                    "EUR".to_string(),
                ),
            ],
            compte_cible: "Assets:Banque:CompteCourant".to_string(),
            devise: "EUR".to_string(),
            avertissements: Vec::new(),
        };
        assert!(
            !est_doublon(&existants, &BTreeSet::new(), &t),
            "libellé différent → pas doublon"
        );
        t.libelle = "Achat A".to_string();
        assert!(
            est_doublon(&existants, &BTreeSet::new(), &t),
            "même écriture → doublon"
        );
        t.postings[0].2 = "USD".to_string();
        t.postings[1].2 = "USD".to_string();
        assert!(
            !est_doublon(&existants, &BTreeSet::new(), &t),
            "devise différente → pas doublon"
        );
    }

    /// Brouillon minimal équilibré, pour les règles de doublons.
    fn transaction_importee(date: NaiveDate, libelle: &str) -> TransactionImportee {
        TransactionImportee {
            date,
            flag: '*',
            tiers: None,
            libelle: libelle.to_string(),
            tags: Vec::new(),
            liens: Vec::new(),
            postings: vec![
                (
                    "Expenses:Divers".to_string(),
                    Decimal::new(1000, 2),
                    "EUR".to_string(),
                ),
                (
                    "Assets:Banque:CompteCourant".to_string(),
                    Decimal::new(-1000, 2),
                    "EUR".to_string(),
                ),
            ],
            compte_cible: "Assets:Banque:CompteCourant".to_string(),
            devise: "EUR".to_string(),
            avertissements: Vec::new(),
        }
    }

    #[test]
    fn doublon_par_fitid_malgre_libelle_reecrit() {
        // spec: importer-releve/Détection des doublons/Libellé réécrit par la banque
        let date: NaiveDate = "2026-04-14".parse().expect("date");
        let fitids: BTreeSet<String> = ["ofx-CM-20260414-1".to_string()].into_iter().collect();
        let mut t = transaction_importee(date, "CARREFOUR MARKET");
        t.liens = vec!["ofx-CM-20260414-1".to_string()];
        assert!(
            est_doublon(&[], &fitids, &t),
            "le FITID déjà écrit suffit, quel que soit le libellé"
        );

        // FITID inconnu : nouveauté, même à libellé et montant identiques.
        t.liens = vec!["ofx-CM-20260414-2".to_string()];
        let existants: Vec<CleDoublon> = vec![(
            date,
            "Expenses:Divers".to_string(),
            Decimal::new(1000, 2),
            "EUR".to_string(),
            "CARREFOUR MARKET".to_string(),
        )];
        assert!(
            !est_doublon(&existants, &fitids, &t),
            "un FITID absent du ledger n'est pas un doublon"
        );
    }

    #[test]
    fn fitids_distincts_ne_sont_pas_doublons() {
        // spec: importer-releve/Détection des doublons/Deux achats identiques avec des FITID distincts
        let date: NaiveDate = "2026-04-14".parse().expect("date");
        let mut premier = transaction_importee(date, "CARTE 14/04 BOULANGERIE");
        premier.liens = vec!["ofx-CM-1".to_string()];
        let mut second = premier.clone();
        second.liens = vec!["ofx-CM-2".to_string()];

        let fitids: BTreeSet<String> = BTreeSet::new();
        assert!(!est_doublon(&[], &fitids, &premier));
        assert!(
            !est_doublon(&[], &fitids, &second),
            "deux FITID distincts ne sont pas jumeaux"
        );
    }

    #[test]
    fn marquer_doublons_lit_les_liens_du_ledger() {
        // spec: importer-releve/Détection des doublons/Libellé réécrit par la banque
        let root = std::env::temp_dir().join(format!(
            "rpa-doublons-fitid-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&root).expect("scratch");
        let main = root.join("main.beancount");
        std::fs::write(
            &main,
            concat!(
                "option \"operating_currency\" \"EUR\"\n\n",
                "2026-01-01 open Assets:CC\n",
                "2026-01-01 open Expenses:X\n\n",
                "2026-04-14 * \"CARTE 14/04 CARREFOUR\" ^ofx-CM-1\n",
                "  Expenses:X  10.00 EUR\n",
                "  Assets:CC  -10.00 EUR\n",
            ),
        )
        .expect("ledger de test");

        // Libellé réécrit par la banque, FITID inchangé : doublon.
        let mut t = transaction_importee("2026-04-14".parse().expect("date"), "CARREFOUR MARKET");
        t.liens = vec!["ofx-CM-1".to_string()];
        assert_eq!(
            marquer_doublons(&main, std::slice::from_ref(&t)),
            vec![true],
            "le lien écrit dans le ledger fait le doublon"
        );

        // Même brouillon avec un FITID inconnu : nouveauté.
        t.liens = vec!["ofx-CM-9".to_string()];
        assert_eq!(
            marquer_doublons(&main, std::slice::from_ref(&t)),
            vec![false],
            "un FITID absent du ledger ne fait pas un doublon"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn commit_refuse_un_ledger_charge_mais_invalide() {
        // spec: valider-et-versionner/Commit validé/Ledger chargé mais invalide
        let root = std::env::temp_dir().join(format!(
            "rpa-commit-invalide-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&root).expect("scratch");
        git2::Repository::init(&root).expect("dépôt de test");
        let main = root.join("main.beancount");
        std::fs::write(
            &main,
            concat!(
                "option \"operating_currency\" \"EUR\"\n\n",
                "2026-01-01 open Assets:CC\n",
                "2026-01-01 open Expenses:X\n\n",
                "2026-01-10 * \"Amorce\"\n",
                "  Expenses:X  10.00 EUR\n",
                "  Assets:CC  -10.00 EUR\n\n",
                "2026-02-01 balance Assets:CC 999.00 EUR\n",
            ),
        )
        .expect("ledger de test");

        let chargement = rpa_core::Snapshot::load(&main).expect("le ledger se charge");
        assert!(
            !chargement.is_valid(),
            "une assertion fausse rend le ledger invalide"
        );

        match git_resultat(&main, Some("test")) {
            LoadOutcome::Refuse(motif) => {
                assert!(motif.contains("commit refusé"), "motif : {motif}");
                assert!(
                    motif.contains("E") && motif.contains("corrigez"),
                    "les diagnostics sont cités : {motif}"
                );
            }
            _ => panic!("le commit d'un ledger invalide doit être refusé"),
        }

        let repo = git2::Repository::open(&root).expect("dépôt");
        assert!(repo.head().is_err(), "aucun commit créé");
        let _ = std::fs::remove_dir_all(&root);
    }
}
