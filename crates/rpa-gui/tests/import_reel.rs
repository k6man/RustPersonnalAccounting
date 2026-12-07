//! Import réel des neuf profils livrés : extraction, écriture dans un ledger
//! scratch, rechargement et réimport avec marquage des doublons.
//!
//! Aucune configuration de test n'est injectée : le scratch reçoit une copie
//! exacte de `examples/ledger/`, `importers.toml` compris.

mod common;

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use rpa_core::{Snapshot, Through};
use rpa_gui::worker::{Command, LoadOutcome, TransactionImportee, demarrer};
use rust_decimal::Decimal;
use rustledger_core::NaiveDate;

const TIMEOUT: Duration = Duration::from_secs(30);
const DATE_FIN: &str = "2026-04-30";

struct Operation {
    date: &'static str,
    tiers: &'static str,
    libelle: &'static str,
    centimes: i64,
    contrepartie: &'static str,
}

struct Profil {
    nom: &'static str,
    fichier: &'static str,
    compte: &'static str,
    devise: &'static str,
    /// Liens attendus par transaction (`ofx-…` = FITID OFX), vide pour un CSV.
    liens: &'static [&'static str],
    operations: &'static [Operation],
}

const CM_CSV: &[Operation] = &[
    Operation {
        date: "2026-04-02",
        tiers: "BOULANGERIE",
        libelle: "CB BOULANGERIE",
        centimes: -1250,
        contrepartie: "Expenses:Divers",
    },
    Operation {
        date: "2026-04-03",
        tiers: "NETFLIX",
        libelle: "PRLV NETFLIX",
        centimes: -1599,
        contrepartie: "Expenses:Subscriptions:Streaming",
    },
];

const BOURSORAMA_CSV: &[Operation] = &[
    Operation {
        date: "2026-04-04",
        tiers: "BOULANGERIE",
        libelle: "CB BOULANGERIE",
        centimes: -1251,
        contrepartie: "Expenses:Divers",
    },
    Operation {
        date: "2026-04-05",
        tiers: "NETFLIX",
        libelle: "PRLV NETFLIX",
        centimes: -1598,
        contrepartie: "Expenses:Subscriptions:Streaming",
    },
];

const LCL_CSV: &[Operation] = &[
    Operation {
        date: "2026-04-06",
        tiers: "BOULANGERIE",
        libelle: "CB BOULANGERIE",
        centimes: -1252,
        contrepartie: "Expenses:Divers",
    },
    Operation {
        date: "2026-04-07",
        tiers: "NETFLIX",
        libelle: "PRLV NETFLIX",
        centimes: -1597,
        contrepartie: "Expenses:Subscriptions:Streaming",
    },
];

const BNP_CSV: &[Operation] = &[
    Operation {
        date: "2026-04-08",
        tiers: "BOULANGERIE",
        libelle: "CB BOULANGERIE",
        centimes: -1253,
        contrepartie: "Expenses:Divers",
    },
    Operation {
        date: "2026-04-09",
        tiers: "NETFLIX",
        libelle: "PRLV NETFLIX",
        centimes: -1596,
        contrepartie: "Expenses:Subscriptions:Streaming",
    },
];

const GENERIC_EUR: &[Operation] = &[
    Operation {
        date: "2026-04-10",
        tiers: "BOULANGERIE",
        libelle: "CB BOULANGERIE",
        centimes: -1254,
        contrepartie: "Expenses:Divers",
    },
    Operation {
        date: "2026-04-11",
        tiers: "NETFLIX",
        libelle: "PRLV NETFLIX",
        centimes: -1595,
        contrepartie: "Expenses:Subscriptions:Streaming",
    },
];

const GENERIC_USD: &[Operation] = &[
    Operation {
        date: "2026-04-12",
        tiers: "BOULANGERIE",
        libelle: "CB BOULANGERIE",
        centimes: -1255,
        contrepartie: "Expenses:Divers",
    },
    Operation {
        date: "2026-04-13",
        tiers: "NETFLIX",
        libelle: "PRLV NETFLIX",
        centimes: -1594,
        contrepartie: "Expenses:Subscriptions:Streaming",
    },
];

const CM_OFX: &[Operation] = &[
    Operation {
        date: "2026-04-14",
        tiers: "BOULANGERIE",
        libelle: "BOULANGERIE - CB BOULANGERIE",
        centimes: -1256,
        contrepartie: "Expenses:Unknown",
    },
    Operation {
        date: "2026-04-15",
        tiers: "NETFLIX",
        libelle: "NETFLIX - PRLV NETFLIX",
        centimes: -1593,
        contrepartie: "Expenses:Unknown",
    },
];

const BOURSORAMA_OFX: &[Operation] = &[
    Operation {
        date: "2026-04-16",
        tiers: "BOULANGERIE",
        libelle: "BOULANGERIE - CB BOULANGERIE",
        centimes: -1257,
        contrepartie: "Expenses:Unknown",
    },
    Operation {
        date: "2026-04-17",
        tiers: "NETFLIX",
        libelle: "NETFLIX - PRLV NETFLIX",
        centimes: -1592,
        contrepartie: "Expenses:Unknown",
    },
];

const BNP_OFX: &[Operation] = &[
    Operation {
        date: "2026-04-18",
        tiers: "BOULANGERIE",
        libelle: "BOULANGERIE - CB BOULANGERIE",
        centimes: -1258,
        contrepartie: "Expenses:Unknown",
    },
    Operation {
        date: "2026-04-19",
        tiers: "NETFLIX",
        libelle: "NETFLIX - PRLV NETFLIX",
        centimes: -1591,
        contrepartie: "Expenses:Unknown",
    },
    // Crédit du relevé : le moteur OFX poste un revenu sur `Income:Unknown`.
    Operation {
        date: "2026-04-20",
        tiers: "VIREMENT SALAIRE",
        libelle: "VIREMENT SALAIRE - VIR RECU EMPLOYEUR FICTIF",
        centimes: 185_000,
        contrepartie: "Income:Unknown",
    },
];

const PROFILS: &[Profil] = &[
    Profil {
        nom: "credit-mutuel-csv",
        fichier: "credit-mutuel-2026-04.csv",
        compte: "Liabilities:CreditMutuel:Visa",
        devise: "EUR",
        liens: &[],
        operations: CM_CSV,
    },
    Profil {
        nom: "boursorama-csv",
        fichier: "boursorama-2026-04.csv",
        compte: "Assets:Boursorama:Cheque",
        devise: "EUR",
        liens: &[],
        operations: BOURSORAMA_CSV,
    },
    Profil {
        nom: "lcl-csv",
        fichier: "lcl-2026-04.csv",
        compte: "Assets:LCL:CompteCourant",
        devise: "EUR",
        liens: &[],
        operations: LCL_CSV,
    },
    Profil {
        nom: "bnp-csv",
        fichier: "bnp-2026-04.csv",
        compte: "Assets:BNP:CompteCourant",
        devise: "EUR",
        liens: &[],
        operations: BNP_CSV,
    },
    Profil {
        nom: "generic-euro-csv",
        fichier: "generic-eur-2026-04.csv",
        compte: "Assets:Banque:CompteCourant",
        devise: "EUR",
        liens: &[],
        operations: GENERIC_EUR,
    },
    Profil {
        nom: "generic-usd-csv",
        fichier: "generic-usd-2026-04.csv",
        compte: "Assets:Bank:Checking",
        devise: "USD",
        liens: &[],
        operations: GENERIC_USD,
    },
    Profil {
        nom: "credit-mutuel-ofx",
        fichier: "credit-mutuel-2026-04.ofx",
        compte: "Liabilities:CreditMutuel:Visa",
        devise: "EUR",
        liens: &["ofx-CM-20260414-1", "ofx-CM-20260415-1"],
        operations: CM_OFX,
    },
    Profil {
        nom: "boursorama-ofx",
        fichier: "boursorama-2026-04.ofx",
        compte: "Assets:Boursorama:Cheque",
        devise: "EUR",
        liens: &["ofx-BOURSORAMA-20260416-1", "ofx-BOURSORAMA-20260417-1"],
        operations: BOURSORAMA_OFX,
    },
    Profil {
        nom: "bnp-ofx",
        fichier: "bnp-2026-04.ofx",
        compte: "Assets:BNP:CompteCourant",
        devise: "EUR",
        liens: &[
            "ofx-BNP-20260418-1",
            "ofx-BNP-20260419-1",
            "ofx-BNP-20260420-1",
        ],
        operations: BNP_OFX,
    },
];

struct ImportRecu {
    transactions: Vec<TransactionImportee>,
    doublons: Vec<bool>,
    message: String,
}

fn attendre_import(rx: &Receiver<LoadOutcome>) -> ImportRecu {
    loop {
        match rx
            .recv_timeout(TIMEOUT)
            .unwrap_or_else(|e| panic!("délai d'import dépassé : {e}"))
        {
            LoadOutcome::Importe {
                transactions,
                doublons,
                message,
                ..
            } => {
                return ImportRecu {
                    transactions,
                    doublons,
                    message,
                };
            }
            LoadOutcome::Pret(_) => continue,
            LoadOutcome::Refuse(motif) | LoadOutcome::Echec(motif) => {
                panic!("import refusé : {motif}")
            }
            autre => panic!("résultat inattendu pendant l'import : {autre:?}"),
        }
    }
}

fn attendre_ecriture(rx: &Receiver<LoadOutcome>) -> String {
    loop {
        match rx
            .recv_timeout(TIMEOUT)
            .unwrap_or_else(|e| panic!("délai d'écriture dépassé : {e}"))
        {
            LoadOutcome::Ecrit { message, .. } => return message,
            LoadOutcome::Pret(_) => continue,
            LoadOutcome::Refuse(motif) | LoadOutcome::Echec(motif) => {
                panic!("écriture refusée : {motif}")
            }
            autre => panic!("résultat inattendu pendant l'écriture : {autre:?}"),
        }
    }
}

fn date_iso(date: &str) -> NaiveDate {
    date.parse().unwrap_or_else(|e| panic!("date {date} : {e}"))
}

fn solde(snapshot: &Snapshot, compte: &str, devise: &str) -> Decimal {
    snapshot
        .balance_of(compte, date_iso(DATE_FIN), Through::EndOfDay)
        .unwrap_or_else(|e| panic!("solde de {compte} : {e}"))
        .and_then(|soldes| soldes.get(devise).copied())
        .unwrap_or(Decimal::ZERO)
}

fn fixture(nom: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/import")
        .join(nom)
}

/// Vrai si le test tourne dans une CI (où `rledger` est obligatoire).
fn en_ci() -> bool {
    std::env::var("CI").is_ok_and(|valeur| !valeur.is_empty() && valeur != "0" && valeur != "false")
}

/// Vérifie le binaire `rledger` épinglé. En CI, son absence est un échec :
/// sinon la CI serait verte alors que le test d'import n'a jamais tourné.
fn rledger_verifie() -> bool {
    let sortie = std::process::Command::new("rledger")
        .arg("--version")
        .output();
    let sortie = match sortie {
        Ok(sortie) => sortie,
        Err(e) => {
            let motif = format!("rledger introuvable : {e}");
            if en_ci() {
                panic!("{motif} — binaire requis en CI (cargo binstall rustledger@0.25.0)");
            }
            eprintln!("{motif} → test d'import réel ignoré localement");
            return false;
        }
    };
    if !sortie.status.success() {
        let motif = format!(
            "rledger --version a échoué (code {:?}) : {}",
            sortie.status.code(),
            String::from_utf8_lossy(&sortie.stderr).trim()
        );
        if en_ci() {
            panic!("{motif} — binaire requis en CI (cargo binstall rustledger@0.25.0)");
        }
        eprintln!("{motif} → test d'import réel ignoré localement");
        return false;
    }

    let version = format!(
        "{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    assert!(
        version.split_whitespace().any(|mot| mot == "0.25.0"),
        "rledger 0.25.0 requis (version épinglée), obtenu : {}",
        version.trim()
    );
    true
}

/// Le worker ferme son canal à la fin du test ; le scratch est supprimé même
/// en cas d'échec d'assertion.
struct Nettoyage(PathBuf);

impl Drop for Nettoyage {
    fn drop(&mut self) {
        common::cleanup(&self.0);
    }
}

#[test]
fn import_reel_ecrit_puis_marque_les_doublons() {
    if !rledger_verifie() {
        return;
    }

    let main = common::ledger_copy();
    let racine_scratch = main
        .parent()
        .and_then(|ledger| ledger.parent())
        .expect("racine du scratch")
        .to_path_buf();
    let _nettoyage = Nettoyage(racine_scratch);

    let config_source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/ledger/importers.toml");
    let config_scratch = main
        .parent()
        .expect("répertoire du ledger")
        .join("importers.toml");
    assert_eq!(
        fs::read_to_string(&config_scratch).expect("importers.toml copié"),
        fs::read_to_string(&config_source).expect("importers.toml livré"),
        "le test ne doit injecter aucune configuration"
    );
    let (config_resolue, resolution) = rpa_core::charger_importers_pour_ledger(&main);
    assert_eq!(
        resolution.chemin.as_deref(),
        Some(config_scratch.as_path()),
        "le worker doit résoudre l'importers.toml du scratch, pas celui du dépôt ni de ~/.config"
    );
    assert_eq!(
        config_resolue.importers.len(),
        9,
        "neuf profils livrés, aucun profil de test"
    );

    let (cmd_tx, out_rx) = demarrer(main.clone());

    for profil in PROFILS {
        let avant = Snapshot::load(&main).expect("ledger scratch chargeable");
        let nb_avant = avant.transactions().len();
        let comptes_ouverts: HashSet<String> = avant
            .accounts()
            .into_iter()
            .map(|compte| compte.account)
            .collect();
        let solde_avant = solde(&avant, profil.compte, profil.devise);
        let fichier_mensuel = rpa_core::monthly_file(&main, date_iso(profil.operations[0].date));
        let fichier_avant = fs::read(&fichier_mensuel).ok();

        cmd_tx
            .send(Command::Importer {
                fichier_source: fixture(profil.fichier),
                profil_name: profil.nom.to_string(),
                compte_cible_override: None,
                currency_override: None,
                detecter_doublons: false,
                suggérer_catégories: false,
            })
            .expect("commande d'import envoyée");

        let recu = attendre_import(&out_rx);
        assert!(
            recu.message
                .contains(&format!("{} transaction(s)", profil.operations.len())),
            "profil {} : message = {}",
            profil.nom,
            recu.message
        );
        assert_eq!(
            recu.transactions.len(),
            profil.operations.len(),
            "profil {} : transactions",
            profil.nom
        );
        assert_eq!(
            recu.doublons,
            vec![false; profil.operations.len()],
            "profil {} : aucune ligne n'est encore un doublon",
            profil.nom
        );

        // La preview ne doit rien écrire.
        let apercu = Snapshot::load(&main).expect("ledger après preview");
        assert_eq!(
            apercu.transactions().len(),
            nb_avant,
            "profil {} : la preview a écrit dans le ledger",
            profil.nom
        );
        assert_eq!(
            fs::read(&fichier_mensuel).ok(),
            fichier_avant,
            "profil {} : la preview a modifié le fichier mensuel",
            profil.nom
        );

        for (indice, (transaction, operation)) in
            recu.transactions.iter().zip(profil.operations).enumerate()
        {
            let montant = Decimal::new(operation.centimes, 2);
            assert_eq!(
                transaction.date.to_string(),
                operation.date,
                "profil {} : date",
                profil.nom
            );
            assert_eq!(
                transaction.tiers.as_deref(),
                Some(operation.tiers),
                "profil {} : tiers",
                profil.nom
            );
            assert_eq!(
                transaction.libelle, operation.libelle,
                "profil {} : libellé",
                profil.nom
            );
            let liens_attendus: Vec<String> = profil
                .liens
                .get(indice)
                .map(|lien| vec![(*lien).to_string()])
                .unwrap_or_default();
            assert_eq!(
                transaction.liens, liens_attendus,
                "profil {} : liens (FITID)",
                profil.nom
            );
            assert_eq!(
                transaction.devise, profil.devise,
                "profil {} : devise",
                profil.nom
            );
            assert_eq!(
                transaction.compte_cible, profil.compte,
                "profil {} : compte cible",
                profil.nom
            );
            assert_eq!(
                transaction.compte_contrepartie(),
                Some(operation.contrepartie),
                "profil {} : contrepartie",
                profil.nom
            );

            let (_, montant_cible, devise_cible) = transaction
                .postings
                .iter()
                .find(|(compte, _, _)| compte == profil.compte)
                .unwrap_or_else(|| panic!("profil {} : posting cible absent", profil.nom));
            assert_eq!(
                *montant_cible, montant,
                "profil {} : montant cible",
                profil.nom
            );
            assert_eq!(
                devise_cible, profil.devise,
                "profil {} : devise cible",
                profil.nom
            );

            let (_, montant_contrepartie, devise_contrepartie) = transaction
                .postings
                .iter()
                .find(|(compte, _, _)| compte == operation.contrepartie)
                .unwrap_or_else(|| {
                    panic!("profil {} : posting de contrepartie absent", profil.nom)
                });
            assert_eq!(
                *montant_contrepartie, -montant,
                "profil {} : signe de la contrepartie",
                profil.nom
            );
            assert_eq!(
                devise_contrepartie, profil.devise,
                "profil {} : devise de la contrepartie",
                profil.nom
            );

            for (compte, _, _) in &transaction.postings {
                assert!(
                    comptes_ouverts.contains(compte),
                    "profil {} : compte {compte} non ouvert",
                    profil.nom
                );
            }
        }

        let brouillons: Vec<_> = recu
            .transactions
            .iter()
            .map(TransactionImportee::vers_brouillon)
            .collect();
        cmd_tx
            .send(Command::ImporterEcrire {
                transactions: brouillons,
            })
            .expect("commande d'écriture envoyée");
        let message = attendre_ecriture(&out_rx);
        assert!(
            message.contains("écrite dans"),
            "profil {} : message d'écriture = {message}",
            profil.nom
        );

        let apres = Snapshot::load(&main).expect("ledger après écriture");
        assert_eq!(
            apres.transactions().len(),
            nb_avant + profil.operations.len(),
            "profil {} : transactions après écriture",
            profil.nom
        );
        assert!(
            fichier_mensuel.exists(),
            "profil {} : fichier mensuel absent : {}",
            profil.nom,
            fichier_mensuel.display()
        );
        let contenu = fs::read_to_string(&fichier_mensuel).expect("fichier mensuel lisible");
        for operation in profil.operations {
            assert!(
                contenu.contains(operation.date),
                "profil {} : date {} absente du fichier mensuel",
                profil.nom,
                operation.date
            );
            assert!(
                contenu.contains(operation.libelle),
                "profil {} : libellé {} absent du fichier mensuel",
                profil.nom,
                operation.libelle
            );
        }
        // Le FITID d'un relevé OFX doit survivre jusqu'au ledger écrit.
        for lien in profil.liens {
            assert!(
                contenu.contains(&format!("^{lien}")),
                "profil {} : FITID ^{lien} absent du fichier mensuel",
                profil.nom
            );
        }

        let attendu: Decimal = profil
            .operations
            .iter()
            .map(|operation| Decimal::new(operation.centimes, 2))
            .sum();
        let solde_apres = solde(&apres, profil.compte, profil.devise);
        assert_eq!(
            solde_apres - solde_avant,
            attendu,
            "profil {} : variation du solde de {}",
            profil.nom,
            profil.compte
        );

        // Réimport sans `--existing` : le worker marque localement toutes les
        // lignes déjà écrites, sans nouvelle écriture.
        let contenu_avant_reimport = fs::read(&fichier_mensuel).expect("fichier mensuel");
        let nb_avant_reimport = apres.transactions().len();
        cmd_tx
            .send(Command::Importer {
                fichier_source: fixture(profil.fichier),
                profil_name: profil.nom.to_string(),
                compte_cible_override: None,
                currency_override: None,
                detecter_doublons: false,
                suggérer_catégories: false,
            })
            .expect("commande de réimport envoyée");
        let reimport = attendre_import(&out_rx);
        assert_eq!(
            reimport.doublons,
            vec![true; profil.operations.len()],
            "profil {} : réimport non marqué comme doublon",
            profil.nom
        );
        assert_eq!(
            fs::read(&fichier_mensuel).expect("fichier mensuel"),
            contenu_avant_reimport,
            "profil {} : le réimport a modifié le fichier mensuel",
            profil.nom
        );
        let apres_reimport = Snapshot::load(&main).expect("ledger après réimport");
        assert_eq!(
            apres_reimport.transactions().len(),
            nb_avant_reimport,
            "profil {} : le réimport a écrit des transactions",
            profil.nom
        );
    }
}
