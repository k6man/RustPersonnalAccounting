//! Écran Import bancaire — preview et confirmation des transactions extraites.
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, TableState},
};
use ratatui_explorer::{FileExplorer, Theme};

use crate::saisie::Brouillon;
use crate::widgets::text_input::TextInput;
use crate::worker::TransactionImportee;
use rpa_core::importer::{
    ImporterProfile, ResolutionImporters, SourceImporters, charger_importers_pour_ledger,
};

/// Action utilisateur retournée par l'écran Import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Aucune action.
    Aucun,
    /// Ouvrir l'explorateur de fichiers intégré.
    OuvrirExplorateur,
    /// Lancer l'import du relevé retenu dans `UiState::fichier_source`.
    ImporterFichier,
    /// Confirmer l'écriture des transactions en preview.
    ConfirmerEcriture,
    /// Recharger les profils (importers.toml modifié).
    RechargerProfils,
    /// Annuler / reset.
    Annuler,
    /// Quitter l'écran : retour au Tableau de bord (Esc, comme les autres onglets).
    RetourDashboard,
}

/// Champ d'un brouillon corrigeable dans la preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChampCorrige {
    /// Libellé (narration) de la transaction.
    Libelle,
    /// Compte de contrepartie : la catégorie écrite en face du compte du profil.
    CompteContrepartie,
}

impl ChampCorrige {
    /// Invite affichée dans la barre de correction.
    #[must_use]
    fn invite(self) -> &'static str {
        match self {
            Self::Libelle => " Libellé ",
            Self::CompteContrepartie => " Compte de contrepartie ",
        }
    }
}

/// Correction en cours d'un champ d'un brouillon de la preview.
#[derive(Debug)]
pub struct Correction {
    /// Index de la ligne corrigée dans `preview`.
    pub index: usize,
    /// Champ corrigé (libellé ou compte de contrepartie).
    pub champ: ChampCorrige,
    /// Champ de saisie prérempli avec la valeur courante.
    pub saisie: TextInput,
}

/// État de l'écran Import.
#[derive(Debug, Default)]
pub struct UiState {
    /// Profils disponibles (chargés au premier rendu).
    pub profils: Vec<ImporterProfile>,
    /// Index du profil sélectionné.
    pub profil_selectionne: usize,
    /// Résolution du fichier importers.toml (pour affichage info).
    pub resolution: Option<ResolutionImporters>,
    /// Fichier source sélectionné (via rfd).
    pub fichier_source: Option<PathBuf>,
    /// Transactions en preview (remplies après LoadOutcome::Importe).
    pub preview: Vec<TransactionImportee>,
    /// Une entrée par ligne de `preview` : la ligne sera-t-elle écrite ?
    /// (Espace bascule ; les lignes ignorées ne partent pas au writer.)
    pub incluses: Vec<bool>,
    /// Correction du libellé en cours (None = aucune édition ouverte).
    pub correction: Option<Correction>,
    /// Message de l'import.
    pub message_import: Option<String>,
    /// Avertissements de l'import.
    pub avertissements_import: Vec<String>,
    /// État de la table de preview (sélection, scroll).
    pub table_state: TableState,
    /// Hauteur visible de la table (mesurée au rendu).
    pub table_visibles: usize,
    /// Scroll vertical de la table.
    pub defilement: usize,
    /// En cours de chargement (entre Command::Importer et LoadOutcome).
    pub en_chargement: bool,
    /// Dernière erreur (si LoadOutcome::Refuse/Echec).
    pub derniere_erreur: Option<String>,
    /// Champ de saisie pour le chemin de fichier (si on veut le taper manuellement).
    pub champ_fichier: TextInput,
    /// Explorateur de fichiers intégré (choix du relevé, touche `f`).
    /// `FileExplorer` n'est pas `Clone` : il vit dans la vue, jamais dans le worker.
    pub explorateur: Option<FileExplorer>,
    /// Activer la détection de doublons (--existing).
    pub detecter_doublons: bool,
    /// Activer la suggestion de catégories ML (--suggest-categories).
    pub suggérer_catégories: bool,
    /// Profil d'import par défaut configuré dans les préférences (nom du profil).
    /// Utilisé au chargement pour pré-sélectionner le bon profil.
    pub profil_defaut: Option<String>,
    /// Profils chargés au moins une fois : `importers.toml` n'est plus relu à
    /// chaque image (une config sans profil ne boucle plus sur un écran vide).
    pub profils_charges: bool,
    /// Motif d'une configuration d'import illisible — affiché pour que
    /// « aucun profil » ne soit pas une impasse silencieuse.
    pub erreur_profils: Option<String>,
    /// Une entrée par ligne de `preview` : déjà présente dans le ledger ?
    pub doublons: Vec<bool>,
}

impl UiState {
    /// Charge les profils depuis le ledger actif.
    pub fn charger_profils(&mut self, main: &std::path::Path) {
        let (config, resolution) = charger_importers_pour_ledger(main);
        self.erreur_profils = resolution.avertissement.clone();
        self.profils = config.importers;
        self.resolution = Some(resolution);
        self.profils_charges = true;

        // Si un profil par défaut est configuré, essayer de le sélectionner
        if let Some(ref defaut) = self.profil_defaut {
            if let Some(pos) = self.profils.iter().position(|p| p.name == *defaut) {
                self.profil_selectionne = pos;
            } else {
                // Profil par défaut introuvable → fallback sur le premier
                self.profil_selectionne = 0;
            }
        } else if self.profil_selectionne >= self.profils.len() {
            // Aucun profil par défaut → premier profil
            self.profil_selectionne = 0;
        }
    }

    /// Change de profil : la preview de l'ancien profil ne doit jamais
    /// pouvoir être écrite avec l'en-tête du nouveau (revue 0.2.2, M20).
    fn invalider_preview(&mut self) {
        self.preview.clear();
        self.incluses.clear();
        self.doublons.clear();
        self.correction = None;
        self.table_state = TableState::default();
        self.defilement = 0;
        self.avertissements_import.clear();
        self.message_import = Some("profil changé — relancez l'extraction".to_string());
    }

    /// Réinitialise l'état après une écriture confirmée.
    pub fn reset_apres_ecriture(&mut self) {
        self.preview.clear();
        self.incluses.clear();
        self.doublons.clear();
        self.correction = None;
        self.message_import = None;
        self.avertissements_import.clear();
        self.fichier_source = None;
        self.derniere_erreur = None;
        self.table_state = TableState::default();
        self.defilement = 0;
        self.champ_fichier = TextInput::new();
        self.doublons.clear();
        // Un import réussi ne doit jamais laisser l'onglet en chargement
        // (spinner permanent, touches avalées, Échap qui annonce « annulé »).
        self.en_chargement = false;
        self.derniere_erreur = None;
        self.message_import = Some("import terminé — écran prêt pour un nouvel import".to_string());
    }

    /// Ouvre l'explorateur intégré, positionné sur le dossier du dernier
    /// fichier choisi (à défaut, le dossier personnel).
    pub fn ouvrir_explorateur(&mut self) {
        let theme = Theme::default()
            .with_block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Cyan)),
            )
            .with_title_bottom(|_| {
                Line::from(" ↑/↓ naviguer · Entrée ouvrir/choisir · Échap annuler ")
            })
            .add_default_title();
        match FileExplorer::with_theme(theme) {
            Ok(mut explorateur) => {
                let depart = self
                    .fichier_source
                    .as_ref()
                    .and_then(|fichier| fichier.parent().map(std::path::Path::to_path_buf))
                    .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
                    .filter(|dossier| dossier.is_dir());
                if let Some(depart) = depart {
                    // Un dossier illisible laisse l'explorateur sur le cwd du processus.
                    let _ = explorateur.set_cwd(depart);
                }
                self.explorateur = Some(explorateur);
                self.derniere_erreur = None;
            }
            Err(e) => {
                self.derniere_erreur = Some(format!("explorateur de fichiers indisponible : {e}"));
            }
        }
    }

    /// Touches de l'explorateur ouvert : la navigation est déléguée au crate,
    /// Entrée retient un fichier ou descend dans un dossier, Échap referme.
    fn on_key_explorateur(&mut self, key: KeyEvent) -> Action {
        if key.code == KeyCode::Esc {
            self.explorateur = None;
            return Action::Aucun;
        }

        // Entrée sur un fichier le retient ; sur un dossier, le crate y descend.
        let fichier = self.explorateur.as_ref().and_then(|explorateur| {
            let courant = explorateur.current();
            (key.code == KeyCode::Enter && !courant.is_dir()).then(|| courant.path().to_path_buf())
        });
        if let Some(fichier) = fichier {
            self.explorateur = None;
            return if self.preparer_import(fichier) {
                Action::ImporterFichier
            } else {
                Action::Aucun
            };
        }

        let resultat = self
            .explorateur
            .as_mut()
            .map(|explorateur| explorateur.handle(&crossterm::event::Event::Key(key)));
        if let Some(Err(e)) = resultat {
            self.explorateur = None;
            self.derniere_erreur = Some(format!("explorateur de fichiers : {e}"));
        }
        Action::Aucun
    }

    /// Retient le relevé à importer et remet la preview à zéro. Sans profil
    /// chargé, l'import est refusé avec un motif et l'écran reste utilisable
    /// (au lieu de rester en chargement pour toujours). Renvoie `true` quand
    /// l'extraction peut être demandée au worker.
    #[must_use]
    pub fn preparer_import(&mut self, fichier: PathBuf) -> bool {
        // Config résolue mais aucun profil exploitable (fichier vide ou
        // illisible) : refus immédiat avec motif. Sans fichier du tout, le
        // worker refuse l'extraction avec son propre message.
        let config_sans_profil = self.profils_charges
            && self.profils.is_empty()
            && self
                .resolution
                .as_ref()
                .is_some_and(ResolutionImporters::fichier_trouve);
        if config_sans_profil {
            self.en_chargement = false;
            self.fichier_source = None;
            self.derniere_erreur = Some(
                "aucun profil d'import chargé — vérifiez importers.toml, puis 'r' pour recharger"
                    .to_string(),
            );
            return false;
        }
        self.fichier_source = Some(fichier);
        self.en_chargement = true;
        self.derniere_erreur = None;
        self.preview.clear();
        self.incluses.clear();
        self.message_import = None;
        self.avertissements_import.clear();
        self.table_state = TableState::default();
        self.defilement = 0;
        self.champ_fichier = TextInput::new();
        self.doublons.clear();
        true
    }

    /// Profil actuellement sélectionné.
    pub fn profil_actuel(&self) -> Option<&ImporterProfile> {
        self.profils.get(self.profil_selectionne)
    }

    /// La ligne `index` sera-t-elle écrite ? Vrai par défaut : une preview
    /// fraîche inclut toutes ses lignes, sauf les doublons.
    #[must_use]
    pub fn est_incluse(&self, index: usize) -> bool {
        self.incluses.get(index).copied().unwrap_or(true)
    }

    /// La ligne `index` est-elle déjà présente dans le ledger ?
    #[must_use]
    pub fn est_doublon(&self, index: usize) -> bool {
        self.doublons.get(index).copied().unwrap_or(false)
    }

    /// Nombre de brouillons retenus pour l'écriture.
    #[must_use]
    pub fn nb_incluses(&self) -> usize {
        (0..self.preview.len())
            .filter(|indice| self.est_incluse(*indice))
            .count()
    }

    /// Brouillons à écrire, dans l'ordre de la preview (les lignes ignorées
    /// et leurs corrections non validées ne partent pas au writer).
    #[must_use]
    pub fn brouillons_inclus(&self) -> Vec<Brouillon> {
        self.preview
            .iter()
            .enumerate()
            .filter(|(indice, _)| self.est_incluse(*indice))
            .map(|(_, transaction)| transaction.vers_brouillon())
            .collect()
    }

    /// Bascule l'inclusion de la ligne (Espace) : un brouillon ignoré reste
    /// affiché mais n'est pas écrit.
    fn basculer_inclusion(&mut self, index: usize) {
        self.synchroniser_inclusions();
        if let Some(incluse) = self.incluses.get_mut(index) {
            *incluse = !*incluse;
        }
    }

    /// Tout inclure ou tout exclure (touche `a`), selon l'état courant.
    fn basculer_tout(&mut self) {
        self.synchroniser_inclusions();
        let toutes_incluses = !self.incluses.is_empty() && self.incluses.iter().all(|i| *i);
        self.incluses.fill(!toutes_incluses);
    }

    fn synchroniser_inclusions(&mut self) {
        if self.incluses.len() != self.preview.len() {
            self.incluses.resize(self.preview.len(), true);
        }
    }

    /// Ouvre la correction d'un champ de la ligne sélectionnée (`e` libellé,
    /// `c` compte de contrepartie), préremplie avec la valeur courante.
    fn ouvrir_correction(&mut self, index: usize, champ: ChampCorrige) {
        let Some(transaction) = self.preview.get(index) else {
            return;
        };
        let valeur = match champ {
            ChampCorrige::Libelle => transaction.libelle.clone(),
            ChampCorrige::CompteContrepartie => transaction
                .compte_contrepartie()
                .unwrap_or(&transaction.compte_cible)
                .to_string(),
        };
        self.correction = Some(Correction {
            index,
            champ,
            saisie: TextInput::with_value(valeur),
        });
        if let Some(correction) = self.correction.as_mut() {
            correction.saisie.set_focused(true);
        }
    }

    /// Valide la correction (Entrée) : la valeur saisie remplace celle du
    /// brouillon (une saisie vide conserve l'ancienne). Aucune écriture ici.
    fn valider_correction(&mut self) {
        if let Some(correction) = self.correction.take() {
            let valeur = correction.saisie.value.trim().to_string();
            if let Some(transaction) = self.preview.get_mut(correction.index)
                && !valeur.is_empty()
            {
                match correction.champ {
                    ChampCorrige::Libelle => transaction.libelle = valeur,
                    ChampCorrige::CompteContrepartie => {
                        transaction.remplacer_contrepartie(&valeur);
                    }
                }
            }
        }
    }

    /// Gère les touches clavier. Retourne une Action à exécuter par l'appelant (App).
    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        // Si un chargement est en cours, ne consommer que Esc (annule).
        if self.en_chargement {
            if key.code == KeyCode::Esc {
                self.en_chargement = false;
                self.derniere_erreur = Some("import annulé".to_string());
                return Action::Annuler;
            }
            return Action::Aucun;
        }

        // Explorateur ouvert : il possède le clavier (Échap le referme).
        if self.explorateur.is_some() {
            return self.on_key_explorateur(key);
        }

        // Correction du libellé ouverte : elle consomme toutes les touches
        // (r, l, e, a y sont du texte) ; Entrée valide, Échap annule.
        if self.correction.is_some() {
            match key.code {
                KeyCode::Enter => self.valider_correction(),
                KeyCode::Esc => self.correction = None,
                _ => {
                    if let Some(correction) = self.correction.as_mut() {
                        correction.saisie.on_key(key);
                    }
                }
            }
            return Action::Aucun;
        }

        // Si le champ fichier a le focus, laisser TextInput le gérer
        if self.champ_fichier.focused {
            self.champ_fichier.on_key(key);
            if key.code == KeyCode::Enter {
                let chemin = self.champ_fichier.value.trim().to_string();
                if !chemin.is_empty() {
                    return if self.preparer_import(PathBuf::from(chemin)) {
                        Action::ImporterFichier
                    } else {
                        Action::Aucun
                    };
                }
            }
            return Action::Aucun;
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('k') if key.modifiers == KeyModifiers::NONE => {
                self.selection_precedente();
                Action::Aucun
            }
            KeyCode::Down | KeyCode::Char('j') if key.modifiers == KeyModifiers::NONE => {
                self.selection_suivante();
                Action::Aucun
            }
            KeyCode::PageUp => {
                self.defilement_page_haut();
                Action::Aucun
            }
            KeyCode::PageDown => {
                self.defilement_page_bas();
                Action::Aucun
            }
            KeyCode::Home => {
                self.table_state.select(Some(0));
                self.defilement = 0;
                Action::Aucun
            }
            KeyCode::End => {
                if !self.preview.is_empty() {
                    self.table_state.select(Some(self.preview.len() - 1));
                    self.ajuster_defilement_pour_selection();
                }
                Action::Aucun
            }
            KeyCode::Left | KeyCode::Char('h') if key.modifiers == KeyModifiers::NONE => {
                // Profil précédent
                let avant = self.profil_selectionne;
                if self.profil_selectionne > 0 {
                    self.profil_selectionne -= 1;
                }
                if self.profil_selectionne != avant {
                    self.invalider_preview();
                }
                Action::Aucun
            }
            KeyCode::Right | KeyCode::Char('l') if key.modifiers == KeyModifiers::NONE => {
                // Profil suivant
                let avant = self.profil_selectionne;
                if self.profil_selectionne + 1 < self.profils.len() {
                    self.profil_selectionne += 1;
                }
                if self.profil_selectionne != avant {
                    self.invalider_preview();
                }
                Action::Aucun
            }
            KeyCode::Char(' ') => {
                // Espace = inclure/ignorer la ligne sélectionnée.
                if let Some(indice) = self.table_state.selected() {
                    self.basculer_inclusion(indice);
                }
                Action::Aucun
            }
            KeyCode::Char('a') if key.modifiers == KeyModifiers::NONE => {
                // a = tout inclure / tout exclure.
                self.basculer_tout();
                Action::Aucun
            }
            KeyCode::Char('e') if key.modifiers == KeyModifiers::NONE => {
                // e = corriger le libellé de la ligne sélectionnée.
                if let Some(indice) = self.table_state.selected() {
                    self.ouvrir_correction(indice, ChampCorrige::Libelle);
                }
                Action::Aucun
            }
            KeyCode::Char('c') if key.modifiers == KeyModifiers::NONE => {
                // c = corriger le compte de contrepartie (la catégorie).
                if let Some(indice) = self.table_state.selected() {
                    self.ouvrir_correction(indice, ChampCorrige::CompteContrepartie);
                }
                Action::Aucun
            }
            KeyCode::Enter => {
                if self.fichier_source.is_none() {
                    // Pas encore de fichier → ouvrir champ pour taper chemin ou utiliser rfd
                    self.champ_fichier = TextInput::new();
                    self.champ_fichier.set_focused(true);
                    Action::Aucun
                } else if !self.preview.is_empty() {
                    // Preview présente → confirmer écriture des seules lignes incluses.
                    if self.nb_incluses() == 0 {
                        self.derniere_erreur = Some(
                            "aucune ligne incluse — Espace pour inclure une ligne, a pour tout inclure"
                                .to_string(),
                        );
                        Action::Aucun
                    } else {
                        Action::ConfirmerEcriture
                    }
                } else {
                    Action::Aucun
                }
            }
            KeyCode::Char('r') if key.modifiers == KeyModifiers::NONE => {
                // r = recharger les profils (si importers.toml modifié)
                Action::RechargerProfils
            }
            KeyCode::Char('d') if key.modifiers == KeyModifiers::NONE => {
                // d = basculer détection doublons (--existing)
                self.detecter_doublons = !self.detecter_doublons;
                // Si on désactive la détection doublons, désactiver aussi la suggestion catégories
                if !self.detecter_doublons {
                    self.suggérer_catégories = false;
                }
                Action::Aucun
            }
            KeyCode::Char('m') if key.modifiers == KeyModifiers::NONE => {
                // m = basculer suggestion catégories ML (--suggest-categories)
                // Nécessite que la détection doublons soit active
                if self.detecter_doublons {
                    self.suggérer_catégories = !self.suggérer_catégories;
                }
                Action::Aucun
            }
            KeyCode::Esc => {
                // Esc = retour au Tableau de bord, comme sur les autres
                // onglets ; la preview est conservée pour un retour.
                Action::RetourDashboard
            }
            KeyCode::Char('f') if key.modifiers == KeyModifiers::NONE => {
                // f = choisir le relevé dans l'explorateur intégré.
                self.ouvrir_explorateur();
                Action::Aucun
            }
            _ => Action::Aucun,
        }
    }

    fn selection_precedente(&mut self) {
        let i = match self.table_state.selected() {
            Some(i) if i > 0 => i - 1,
            _ => 0,
        };
        self.table_state.select(Some(i));
        self.ajuster_defilement_pour_selection();
    }

    fn selection_suivante(&mut self) {
        let i = match self.table_state.selected() {
            Some(i) if i + 1 < self.preview.len() => i + 1,
            Some(i) => i,
            None => 0,
        };
        self.table_state.select(Some(i));
        self.ajuster_defilement_pour_selection();
    }

    fn defilement_page_haut(&mut self) {
        let page = self.table_visibles.saturating_sub(1).max(1);
        let i = match self.table_state.selected() {
            Some(i) => i.saturating_sub(page),
            None => 0,
        };
        self.table_state.select(Some(i));
        if self.defilement > i {
            self.defilement = i;
        }
    }

    fn defilement_page_bas(&mut self) {
        let page = self.table_visibles.saturating_sub(1).max(1);
        let i = match self.table_state.selected() {
            Some(i) => (i + page).min(self.preview.len().saturating_sub(1)),
            None => 0,
        };
        self.table_state.select(Some(i));
        self.ajuster_defilement_pour_selection();
    }

    fn ajuster_defilement_pour_selection(&mut self) {
        if let Some(sel) = self.table_state.selected() {
            if sel < self.defilement {
                self.defilement = sel;
            } else if sel >= self.defilement + self.table_visibles {
                self.defilement = sel + 1 - self.table_visibles;
            }
        }
    }

    /// Traite le LoadOutcome reçu du worker.
    pub fn traiter_outcome(&mut self, outcome: &crate::worker::LoadOutcome) {
        use crate::worker::LoadOutcome;
        self.en_chargement = false;
        match outcome {
            LoadOutcome::Importe {
                transactions,
                message,
                avertissements,
                doublons,
            } => {
                self.preview = transactions.clone();
                self.doublons = if doublons.len() == self.preview.len() {
                    doublons.clone()
                } else {
                    vec![false; self.preview.len()]
                };
                // Réimport : les lignes déjà présentes sont décochées.
                self.incluses = self.doublons.iter().map(|doublon| !*doublon).collect();
                self.correction = None;
                self.message_import = Some(message.clone());
                self.avertissements_import = avertissements.clone();
                if !self.preview.is_empty() {
                    self.table_state.select(Some(0));
                }
                self.defilement = 0;
            }
            LoadOutcome::Refuse(msg) => {
                self.derniere_erreur = Some(msg.clone());
            }
            LoadOutcome::Echec(msg) => {
                self.derniere_erreur = Some(msg.clone());
            }
            LoadOutcome::Ecrit { .. } => {
                // Écriture confirmée : reset pour nouvelle import
                self.reset_apres_ecriture();
            }
            _ => {} // Autres outcomes ignorés
        }
    }
}

/// Rend l'écran Import.
///
/// Aucune I/O ici : les profils d'import sont chargés à l'entrée de l'onglet
/// (`App::charger_profils_import`) ou sur `r`, jamais pendant le dessin.
pub fn render(f: &mut Frame, etat: &mut UiState, area: Rect) {
    // Hauteurs calculées depuis le contenu pour ne cliper aucune ligne :
    // l'en-tête empile profil, compte, fichier, résolution, options ; la
    // bande messages empile erreur ou succès + avertissements. La barre
    // d'aide a besoin de 2 lignes intérieures pour wrapper à 120 colonnes.
    let nb_lignes_entete =
        3 + u16::from(etat.profil_actuel().is_some()) + u16::from(etat.resolution.is_some());
    let nb_messages = (usize::from(
        etat.derniere_erreur.is_some()
            || etat.erreur_profils.is_some()
            || etat.message_import.is_some(),
    ) + etat.avertissements_import.len())
    .max(1);
    let hauteur_aide: u16 = if etat.correction.is_some() { 3 } else { 4 };

    // Layout principal : 4 zones
    // 1. En-tête (profil + fichier + résolution)
    // 2. Tableau preview
    // 3. Bande avertissements / message
    // 4. Barre d'aide / boutons
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(nb_lignes_entete + 2), // En-tête
            Constraint::Min(10),                      // Tableau preview
            Constraint::Length(u16::try_from(nb_messages + 2).unwrap_or(u16::MAX)), // Avertissements / message
            Constraint::Length(hauteur_aide), // Aide / boutons
        ])
        .split(area);

    // === 1. En-tête ===
    render_entete(f, etat, chunks[0]);

    // === 2. Tableau preview ===
    render_tableau(f, etat, chunks[1]);

    // === 3. Avertissements / message ===
    render_avertissements(f, etat, chunks[2]);

    // === 4. Barre d'aide / boutons ===
    render_aide(f, etat, chunks[3]);

    // === 5. Explorateur de fichiers, en superposition ===
    render_explorateur(f, etat, area);
}

/// Superpose l'explorateur de fichiers intégré au centre de l'écran.
fn render_explorateur(f: &mut Frame, etat: &UiState, area: Rect) {
    let Some(explorateur) = etat.explorateur.as_ref() else {
        return;
    };
    let bande = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(area)[1];
    let zone = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(bande)[1];
    f.render_widget(Clear, zone);
    f.render_widget(&explorateur.widget(), zone);
}

fn render_entete(f: &mut Frame, etat: &mut UiState, area: Rect) {
    let profil = etat.profil_actuel();
    let resolution = &etat.resolution;

    let mut lignes = Vec::new();

    // Ligne 1 : Profil
    let profil_txt = if let Some(p) = profil {
        format!("Profil : {}  (type: {})", p.name, p.r#type)
    } else {
        "Profil : aucun disponible".to_string()
    };
    lignes.push(Line::from(profil_txt).style(Style::default().fg(Color::Cyan)));

    // Ligne 2 : Compte cible / devise du profil
    if let Some(p) = profil {
        let compte = &p.account;
        let devise = p.currency.as_deref().unwrap_or("EUR");
        lignes.push(
            Line::from(format!("Compte cible : {}  |  Devise : {}", compte, devise))
                .style(Style::default().fg(Color::Gray)),
        );
    }

    // Ligne 3 : Fichier source sélectionné
    let fichier_txt = if etat.champ_fichier.focused {
        format!("Fichier : {}_", etat.champ_fichier.value)
    } else if let Some(ref f) = etat.fichier_source {
        format!("Fichier : {}", f.display())
    } else {
        "Fichier : aucun (Entrée pour taper le chemin, 'f' pour l'explorateur)".to_string()
    };
    let style_fichier = if etat.fichier_source.is_some() || etat.champ_fichier.focused {
        Style::default().fg(Color::Green)
    } else {
        Style::default().fg(Color::Yellow)
    };
    lignes.push(Line::from(fichier_txt).style(style_fichier));

    // Ligne 4 : Résolution importers.toml
    if let Some(res) = resolution {
        let source_label = match res.source {
            SourceImporters::RacineLedger => "racine du ledger",
            SourceImporters::ConfigLocale => "~/.config/RustPersonnalAccounting/",
            SourceImporters::Aucun => "aucun",
        };
        let chemin = res
            .chemin
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "introuvable".to_string());
        let txt = format!("importers.toml : {} ({})", source_label, chemin);
        let style = if res.fichier_trouve() {
            Color::Gray
        } else {
            Color::Red
        };
        lignes.push(Line::from(txt).style(Style::default().fg(style)));
    }

    // Ligne 5 : Options d'import
    let doublons_coche = if etat.detecter_doublons { "[x]" } else { "[ ]" };
    let categories_coche = if etat.suggérer_catégories {
        "[x]"
    } else {
        "[ ]"
    };
    let options_txt = format!(
        "Options : {} Détection doublons (--existing)  |  {} Catégorisation ML (--suggest-categories)",
        doublons_coche, categories_coche
    );
    lignes.push(Line::from(options_txt).style(Style::default().fg(Color::Gray)));

    let block = Block::default()
        .title(" Import bancaire ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let para = Paragraph::new(Text::from(lignes))
        .block(block)
        .alignment(Alignment::Left);
    f.render_widget(para, area);
}

fn render_tableau(f: &mut Frame, etat: &mut UiState, area: Rect) {
    if etat.preview.is_empty() {
        // Pas de preview : message d'invite
        let txt = if etat.en_chargement {
            "⏳ Import en cours…"
        } else if etat.fichier_source.is_some() {
            "Aucune transaction extraite (fichier vide ou format non reconnu)"
        } else {
            "Sélectionnez un profil (←/→), choisissez un fichier (Entrée ou 'f'), lancez l'import"
        };
        let style = if etat.en_chargement {
            Style::default().fg(Color::Yellow)
        } else if etat.derniere_erreur.is_some() {
            Style::default().fg(Color::Red)
        } else {
            Style::default().fg(Color::Gray)
        };
        let para = Paragraph::new(txt)
            .style(style)
            .alignment(Alignment::Center);
        f.render_widget(para, area);
        return;
    }

    // Colonnes : Incl. | Date | Flag | Tiers | Libellé | Montant | Devise | Compte cible | ⚠
    let header = Row::new(vec![
        Cell::from("Incl.").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Date").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("F").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Tiers").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Libellé").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Montant").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Devise").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Contrepartie").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Dbl.").style(Style::default().add_modifier(Modifier::BOLD)),
    ])
    .height(1)
    .bottom_margin(0);

    // Hauteur visible mesurée avant de découper la fenêtre : la table ne
    // reçoit que les lignes affichées, donc sa sélection est locale.
    let inner = Block::default().borders(Borders::ALL).inner(area);
    etat.table_visibles = inner.height.saturating_sub(1) as usize; // -1 pour l'en-tête
    let debut = etat.defilement.min(etat.preview.len().saturating_sub(1));
    let fin = (debut + etat.table_visibles.max(1)).min(etat.preview.len());
    let lignes_visibles = &etat.preview[debut..fin];

    let rows: Vec<Row> = lignes_visibles
        .iter()
        .enumerate()
        .map(|(idx, t)| {
            let absolu = debut + idx;
            let est_selection = etat.table_state.selected() == Some(absolu);

            let montant_str = t
                .postings
                .iter()
                .find(|(c, _, _)| c == &t.compte_cible)
                .map(|(_, m, d)| format!("{m} {d}"))
                .unwrap_or_else(|| {
                    // Premier posting non nul
                    t.postings
                        .iter()
                        .find(|(_, m, _)| !m.is_zero())
                        .map(|(_, m, d)| format!("{m} {d}"))
                        .unwrap_or_else(|| "0".to_string())
                });

            let montant_style = if t
                .postings
                .iter()
                .any(|(c, m, _)| c == &t.compte_cible && m.is_sign_negative())
            {
                Style::default().fg(Color::Red)
            } else {
                Style::default().fg(Color::Green)
            };

            let incluse = etat.est_incluse(absolu);
            let mut cells = vec![
                Cell::from(if incluse { "[x]" } else { "[ ]" }),
                Cell::from(t.date.to_string()),
                Cell::from(t.flag.to_string()),
                Cell::from(t.tiers.clone().unwrap_or_default()),
                Cell::from(t.libelle.clone()),
                Cell::from(montant_str).style(montant_style),
                Cell::from(t.devise.clone()),
                Cell::from(
                    t.compte_contrepartie()
                        .unwrap_or(&t.compte_cible)
                        .to_string(),
                ),
                Cell::from(if etat.est_doublon(absolu) {
                    "doublon"
                } else if t.avertissements.is_empty() {
                    ""
                } else {
                    "⚠"
                })
                .style(Style::default().fg(Color::Yellow)),
            ];

            if est_selection {
                for cell in &mut cells {
                    *cell = cell.clone().style(
                        Style::default()
                            .bg(Color::Blue)
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD),
                    );
                }
            } else if !incluse {
                // Ligne ignorée : lisible mais visiblement éteinte.
                for cell in &mut cells {
                    *cell = cell.clone().style(Style::default().fg(Color::DarkGray));
                }
            }

            Row::new(cells).height(1)
        })
        .collect();

    // Titre avec indicateur de scroll
    let incluses = etat.nb_incluses();
    let titre = if etat.preview.len() > etat.table_visibles {
        format!(
            " Preview — {incluses}/{} incluses (lignes {}-{} / {}) ",
            etat.preview.len(),
            debut + 1,
            fin,
            etat.preview.len()
        )
    } else {
        format!(" Preview — {incluses}/{} incluses ", etat.preview.len())
    };

    let widths = [
        Constraint::Length(5),  // Incl.
        Constraint::Length(12), // Date
        Constraint::Length(2),  // Flag
        Constraint::Length(12), // Tiers
        Constraint::Min(20),    // Libellé
        Constraint::Length(13), // Montant
        Constraint::Length(6),  // Devise
        Constraint::Min(30),    // Contrepartie (compte complet lisible)
        Constraint::Length(8),  // Doublon / avertissement
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(titre)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .column_spacing(1);

    // La table ne contient que la fenêtre visible : sa sélection est donc
    // locale, sinon la surbrillance porte sur une autre ligne que celle
    // actionnée (Espace, e, c).
    let mut selection_locale = TableState::default();
    selection_locale.select(
        etat.table_state
            .selected()
            .map(|selection| selection.saturating_sub(debut)),
    );
    f.render_stateful_widget(table, area, &mut selection_locale);
}

fn render_avertissements(f: &mut Frame, etat: &UiState, area: Rect) {
    let mut lignes = Vec::new();

    if let Some(ref err) = etat.derniere_erreur {
        lignes.push(Line::from(vec![
            Span::styled(
                "✗ ",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::styled(err.clone(), Style::default().fg(Color::Red)),
        ]));
    } else if let Some(ref err) = etat.erreur_profils {
        lignes.push(Line::from(vec![
            Span::styled(
                "✗ ",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::styled(err.clone(), Style::default().fg(Color::Red)),
        ]));
    } else if let Some(ref msg) = etat.message_import {
        lignes.push(Line::from(vec![
            Span::styled(
                "✓ ",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(msg.clone(), Style::default().fg(Color::Green)),
        ]));
    }

    for av in &etat.avertissements_import {
        lignes.push(Line::from(vec![
            Span::styled(
                "⚠ ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(av.clone(), Style::default().fg(Color::Yellow)),
        ]));
    }

    if lignes.is_empty() {
        lignes.push(
            Line::from("Prêt. Choisissez un fichier et lancez l'import (Entrée ou 'f').")
                .style(Style::default().fg(Color::Gray)),
        );
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Gray));
    let para = Paragraph::new(Text::from(lignes))
        .block(block)
        .wrap(ratatui::widgets::Wrap { trim: true });
    f.render_widget(para, area);
}

fn render_aide(f: &mut Frame, etat: &UiState, area: Rect) {
    // Correction en cours : la barre d'aide devient le champ de saisie.
    if let Some(correction) = &etat.correction {
        let ligne = correction.saisie.ligne_avec_curseur();
        let mut spans = vec![Span::styled(
            correction.champ.invite(),
            Style::default().fg(Color::Gray),
        )];
        spans.extend(ligne.spans);
        spans.push(Span::styled(
            "   [Entrée] valider   [Échap] annuler",
            Style::default().fg(Color::Gray),
        ));
        let aide = Paragraph::new(Line::from(spans)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green)),
        );
        f.render_widget(aide, area);
        return;
    }

    let mut spans = Vec::new();

    // Bouton fichier
    if etat.fichier_source.is_none() && !etat.champ_fichier.focused {
        spans.push(Span::styled(
            " [Entrée] ",
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            "Taper chemin",
            Style::default().fg(Color::White),
        ));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            " [f] ",
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            "Explorateur",
            Style::default().fg(Color::White),
        ));
        spans.push(Span::raw("  "));
    } else if !etat.preview.is_empty() && !etat.en_chargement {
        spans.push(Span::styled(
            " [Entrée] ",
            Style::default()
                .bg(Color::Green)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            "Confirmer écriture",
            Style::default().fg(Color::White),
        ));
        spans.push(Span::raw("  "));
    }

    // Navigation profils
    if etat.profils.len() > 1 {
        spans.push(Span::styled(
            " ←/→ ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ));
        spans.push(Span::styled("Profil", Style::default().fg(Color::White)));
        spans.push(Span::raw("  "));
    }

    // Options d'import
    spans.push(Span::styled(
        " d ",
        Style::default().bg(Color::DarkGray).fg(Color::White),
    ));
    spans.push(Span::styled(
        if etat.detecter_doublons {
            "Doublons ✓"
        } else {
            "Doublons ✗"
        },
        Style::default().fg(Color::White),
    ));
    spans.push(Span::raw("  "));
    spans.push(Span::styled(
        " m ",
        Style::default().bg(Color::DarkGray).fg(Color::White),
    ));
    spans.push(Span::styled(
        if etat.suggérer_catégories {
            "Catégories ML ✓"
        } else {
            "Catégories ML ✗"
        },
        Style::default().fg(Color::White),
    ));
    spans.push(Span::raw("  "));

    // Navigation tableau
    if !etat.preview.is_empty() {
        spans.push(Span::styled(
            " ↑/↓ ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ));
        spans.push(Span::styled("Sélection", Style::default().fg(Color::White)));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            " PgUp/PgDn ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ));
        spans.push(Span::styled("Page", Style::default().fg(Color::White)));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            " Espace ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ));
        spans.push(Span::styled(
            "Inclure/ignorer",
            Style::default().fg(Color::White),
        ));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            " e ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ));
        spans.push(Span::styled("Libellé", Style::default().fg(Color::White)));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            " c ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ));
        spans.push(Span::styled("Compte", Style::default().fg(Color::White)));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            " a ",
            Style::default().bg(Color::DarkGray).fg(Color::White),
        ));
        spans.push(Span::styled("Tout", Style::default().fg(Color::White)));
    }

    // Raccourcis globaux
    spans.push(Span::styled(
        " Esc ",
        Style::default().bg(Color::DarkGray).fg(Color::White),
    ));
    spans.push(Span::styled(
        "Tableau de bord",
        Style::default().fg(Color::White),
    ));
    spans.push(Span::raw("  "));
    spans.push(Span::styled(
        " r ",
        Style::default().bg(Color::DarkGray).fg(Color::White),
    ));
    spans.push(Span::styled(
        "Recharger profils",
        Style::default().fg(Color::White),
    ));

    let aide = Paragraph::new(Line::from(spans))
        .alignment(Alignment::Left)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Gray)),
        )
        .wrap(ratatui::widgets::Wrap { trim: true });
    f.render_widget(aide, area)
}

/// Liste des raccourcis clavier de l'onglet Import.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    use crate::views::aide::{Categorie, Raccourci};
    vec![
        Raccourci::new("↑/↓ (j/k)", "Sélection de ligne", Categorie::Navigation),
        Raccourci::new("PgUp/PgDn", "Défiler par page", Categorie::Navigation),
        Raccourci::new(
            "←/→ (h/l)",
            "Profil précédent / suivant",
            Categorie::Navigation,
        ),
        Raccourci::new("Espace", "Inclure / ignorer la ligne", Categorie::Actions),
        Raccourci::new("a", "Tout inclure / exclure", Categorie::Actions),
        Raccourci::new("e", "Corriger le libellé", Categorie::Actions),
        Raccourci::new(
            "c",
            "Corriger le compte de contrepartie",
            Categorie::Actions,
        ),
        Raccourci::new(
            "Entrée",
            "Importer / Confirmer l'écriture",
            Categorie::Actions,
        ),
        Raccourci::new("f", "Choisir le relevé (explorateur)", Categorie::Actions),
        Raccourci::new("d", "Basculer la détection de doublons", Categorie::Actions),
        Raccourci::new("m", "Basculer la catégorisation ML", Categorie::Actions),
        Raccourci::new("r", "Recharger les profils", Categorie::Actions),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    fn transaction() -> TransactionImportee {
        TransactionImportee {
            date: "2026-04-10".parse().expect("date"),
            flag: '*',
            tiers: None,
            libelle: "Achat".to_string(),
            tags: Vec::new(),
            liens: Vec::new(),
            postings: vec![(
                "Expenses:Divers".to_string(),
                Decimal::new(1000, 2),
                "EUR".to_string(),
            )],
            compte_cible: "Assets:Banque:CompteCourant".to_string(),
            devise: "EUR".to_string(),
            avertissements: Vec::new(),
        }
    }

    #[test]
    fn changement_de_profil_invalide_la_preview() {
        let mut etat = UiState {
            preview: vec![transaction()],
            incluses: vec![true],
            doublons: vec![false],
            message_import: Some("ancien message".to_string()),
            ..UiState::default()
        };
        etat.invalider_preview();
        assert!(etat.preview.is_empty(), "preview de l'ancien profil vidée");
        assert!(etat.incluses.is_empty());
        assert!(etat.doublons.is_empty());
        assert_eq!(
            etat.message_import.as_deref(),
            Some("profil changé — relancez l'extraction")
        );
    }

    #[test]
    fn import_reussi_quitte_l_etat_de_chargement() {
        // spec: importer-releve/État de l'écran Import/Écriture réussie
        let mut etat = UiState {
            en_chargement: true,
            preview: vec![transaction()],
            ..UiState::default()
        };
        etat.reset_apres_ecriture();
        assert!(
            !etat.en_chargement,
            "plus de spinner après un import réussi"
        );
        assert_eq!(etat.derniere_erreur, None);
        assert!(
            etat.message_import
                .as_deref()
                .unwrap_or_default()
                .contains("prêt pour un nouvel import"),
            "message de succès : {:?}",
            etat.message_import
        );
    }
}
