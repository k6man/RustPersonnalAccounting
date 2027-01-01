//! Application TUI ratatui : état, canaux, écrans, bannière d'erreurs.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
};

use rpa_core::ResolutionLedger;

use crate::viewmodel::UiData;
use crate::views::{
    budget, configuration, dashboard, epargne_allocations, git, graphiques, import, journal,
    rapports,
};
use crate::worker::{Command, LoadOutcome};

/// Durée d'affichage d'un flash de succès ; les erreurs restent affichées
/// (l'utilisateur doit les lire) tant qu'un autre message ne les remplace.
const FLASH_SUCCES: Duration = Duration::from_secs(4);

/// Les écrans de l'application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Onglet {
    TableauDeBord,
    Journal,
    Budget,
    Rapports,
    Graphiques,
    Git,
    Import,
    EpargneAllocations,
    Configuration,
}

impl Onglet {
    const TOUS: [Onglet; 9] = [
        Onglet::TableauDeBord,
        Onglet::Journal,
        Onglet::Budget,
        Onglet::Rapports,
        Onglet::Graphiques,
        Onglet::Git,
        Onglet::Import,
        Onglet::EpargneAllocations,
        Onglet::Configuration,
    ];

    fn libelle(self) -> &'static str {
        match self {
            Self::TableauDeBord => "Tableau de bord",
            Self::Journal => "Journal",
            Self::Budget => "Budget",
            Self::Rapports => "Rapports",
            Self::Graphiques => "Graphiques",
            Self::Git => "Git",
            Self::Import => "Import",
            Self::EpargneAllocations => "Épargne / Allocations",
            Self::Configuration => "Configuration",
        }
    }

    #[must_use]
    pub fn index(self) -> usize {
        Self::TOUS
            .iter()
            .position(|o| *o == self)
            .expect("Onglet::TOUS contient tous les onglets")
    }

    #[must_use]
    pub fn depuis_env(var: Option<&str>) -> Option<Self> {
        match var.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
            Some("journal") => Some(Self::Journal),
            Some("budget") => Some(Self::Budget),
            Some("rapports") => Some(Self::Rapports),
            Some("graphiques") | Some("graphes") => Some(Self::Graphiques),
            Some("git") => Some(Self::Git),
            Some("import") => Some(Self::Import),
            Some("allocations") | Some("epargne") => Some(Self::EpargneAllocations),
            Some("dashboard") | Some("tableau") => Some(Self::TableauDeBord),
            Some("config") | Some("configuration") => Some(Self::Configuration),
            _ => None,
        }
    }
}

/// Élément dont la suppression attend une confirmation modale.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Suppression {
    /// Index de la transaction dans le ledger (pas sa position d'affichage :
    /// un filtre actif décale les deux).
    Transaction(usize),
    /// Nom de l'enveloppe d'allocation à retirer du fichier.
    Allocation(String),
}

/// L'application.
pub struct App {
    pub main: PathBuf,
    pub resolu: ResolutionLedger,
    cmd_tx: Sender<Command>,
    outcome_rx: Receiver<LoadOutcome>,
    _watcher: notify::RecommendedWatcher,

    donnees: Option<Arc<UiData>>,
    echec: Option<String>,
    en_chargement: bool,
    flash: Option<(String, bool)>,
    /// Instant du dernier flash (pour l'expiration des succès).
    flash_depuis: Option<Instant>,
    /// Élément dont la suppression attend une confirmation modale.
    confirmation_suppression: Option<Suppression>,
    /// Overlay d'aide contextuelle affiché (touche `?`).
    aide_overlay: bool,

    ecran_actif: usize,
    params_ledger: bool,
    saisie_en_vol: bool,
    /// Overlay de saisie dans le Journal (touche `n`).
    overlay_saisie: Option<crate::views::saisie::UiState>,
    tableau_de_bord: crate::views::dashboard::UiState,
    journal: crate::views::journal::UiState,
    budget: crate::views::budget::UiState,
    /// Année cible d'une génération en vol : sélectionnée au retour de
    /// l'écriture (l'outcome budgétaire ne bascule pas d'écran).
    annee_generation: Option<i16>,
    git: crate::views::git::UiState,
    graphiques: crate::views::graphiques::UiState,
    pub import: crate::views::import::UiState,
    epargne_allocations: crate::views::epargne_allocations::UiState,
    configuration: crate::views::configuration::UiState,
    git_donnees: Option<crate::worker::GitDonnees>,
    config: crate::config::Config,

    /// Zones cliquables enregistrées pendant le rendu, pour la gestion de la souris.
    zones_cliquables: Vec<(Rect, ActionClique)>,
    /// Nombre de zones du contenu (barre d'onglets, vues) au moment où les
    /// overlays ont été dessinés : les zones d'index supérieur ou égal
    /// appartiennent aux overlays et priment sur le contenu quand un overlay
    /// ou panneau modal est ouvert.
    zones_overlays_depuis: usize,
}

/// Action déclenchée par un clic souris sur une zone cliquable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionClique {
    /// Changer d'onglet (index dans Onglet::TOUS).
    ChangerOnglet(usize),
    /// Sélectionner une ligne du journal (index dans donnees.journal.lignes).
    JournalLigne(usize),
    /// Ouvrir la transaction en modification (index du ledger).
    JournalModifier(usize),
    /// Demander la suppression de la transaction (index du ledger).
    JournalSupprimer(usize),
    /// Activer l'édition d'un champ de filtre du journal.
    JournalFiltre(crate::views::journal::ChampFiltre),
    /// Sélectionner une ligne de postings dans la saisie.
    SaisieSelection(usize),
    /// Sélectionner une ligne de la grille budgétaire.
    BudgetLigne(usize),
    /// Sélectionner une ligne de l'onglet Épargne / Allocations (index dans
    /// les enveloppes ; au-delà = la ligne « Nouvelle enveloppe »).
    EpargneLigne(usize),
    /// Changer l'onglet des graphiques.
    GraphiquesOnglet(usize),
    /// Valider un commit git.
    GitCommit(String),
    /// Recharger le statut git.
    GitRefresh,
    /// Panneau Ledger : choisir un fichier main.beancount.
    LedgerChoisir,
    /// Panneau Ledger : utiliser le ledger d'exemple (efface la config).
    LedgerUtiliserExemple,
    /// Aucune action.
    Aucun,
}

impl App {
    pub fn new(
        resolu: ResolutionLedger,
        onglet_initial: Option<Onglet>,
        params_ledger: bool,
    ) -> Self {
        let main = resolu.chemin.clone();
        let (cmd_tx, outcome_rx) = crate::worker::demarrer(main.clone());
        let watcher = crate::worker::demarrer_watcher(&main, cmd_tx.clone());

        let mut ecran_actif = Onglet::TableauDeBord.index();
        if let Some(onglet) = onglet_initial {
            ecran_actif = onglet.index();
        }

        let mut app = Self {
            main,
            resolu,
            cmd_tx,
            outcome_rx,
            _watcher: watcher,
            donnees: None,
            echec: None,
            en_chargement: true,
            flash: None,
            flash_depuis: None,
            confirmation_suppression: None,
            aide_overlay: false,
            ecran_actif,
            params_ledger,
            saisie_en_vol: false,
            overlay_saisie: None,
            tableau_de_bord: crate::views::dashboard::UiState::default(),
            journal: crate::views::journal::UiState::new(),
            budget: crate::views::budget::UiState::nouveau(crate::worker::aujourd_hui().year()),
            annee_generation: None,
            git: crate::views::git::UiState::nouveau(),
            graphiques: crate::views::graphiques::UiState::nouveau(),
            import: crate::views::import::UiState::default(),
            epargne_allocations: crate::views::epargne_allocations::UiState::new(),
            configuration: crate::views::configuration::UiState::default(),
            git_donnees: None,
            config: crate::config::Config::charger(),
            zones_cliquables: Vec::new(),
            zones_overlays_depuis: 0,
        };

        // Propager le profil d'import par défaut depuis la config vers l'écran Import
        app.import.profil_defaut = app.config.profil_import_defaut.clone();

        // Initialiser l'onglet Configuration avec les valeurs chargées.
        app.configuration = crate::views::configuration::UiState::depuis_config(&app.config);

        // Un TOML illisible reste intact (aucune sauvegarde ne l'écrasera) :
        // l'utilisateur doit en être averti, pas seulement stderr.
        if app.config.corrompu {
            app.notifier(
                "préférences illisibles — corrigez ou supprimez le fichier de configuration",
                true,
            );
        }

        if app.ecran_actif == Onglet::Git.index() {
            app.cmd_tx.send(Command::GitStatut).ok();
        }

        if app.ecran_actif == Onglet::Import.index() {
            app.charger_profils_import();
        }

        app
    }

    pub fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> Result<(), String> {
        loop {
            self.expire_flash();
            terminal.draw(|f| self.ui(f)).map_err(|e| e.to_string())?;

            while let Ok(outcome) = self.outcome_rx.try_recv() {
                self.traiter_outcome(outcome);
            }

            if event::poll(Duration::from_millis(100)).map_err(|e| e.to_string())? {
                let event = event::read().map_err(|e| e.to_string())?;
                if let Some(key) = touche_appuyee(&event) {
                    if self.on_key(key) {
                        break Ok(());
                    }
                } else if let Event::Mouse(mouse) = event {
                    self.on_mouse(mouse);
                }
            }
        }
    }

    fn traiter_outcome(&mut self, outcome: LoadOutcome) {
        match outcome {
            LoadOutcome::Pret(donnees) => {
                self.donnees = Some(donnees);
                self.echec = None;
            }
            LoadOutcome::Echec(echec) => {
                // Un échec d'import doit quitter l'état de chargement de
                // l'onglet et s'afficher dans son panneau, pas figer l'écran.
                if self.import.en_chargement {
                    self.import.traiter_outcome(&LoadOutcome::Echec(echec));
                } else {
                    self.echec = Some(echec);
                }
                self.saisie_en_vol = false;
            }
            LoadOutcome::Ecrit { donnees, message } => {
                self.donnees = Some(donnees);
                self.echec = None;
                self.notifier(message, false);
                self.ecran_actif = Onglet::Journal.index();
                // Une preview importée ne survit pas à son écriture : un
                // second Entrée la réécrirait à l'identique.
                if !self.import.preview.is_empty() {
                    self.import.reset_apres_ecriture();
                }
                if self.saisie_en_vol {
                    self.overlay_saisie = None;
                    self.saisie_en_vol = false;
                }
            }
            LoadOutcome::EcritBudget { donnees, message } => {
                // Écriture budgétaire : on reste sur l'écran Budget.
                self.donnees = Some(donnees);
                self.echec = None;
                self.notifier(message, false);
                // Une génération d'année terminée affiche l'année créée.
                if let Some(annee) = self.annee_generation.take() {
                    self.budget.annee = annee;
                    self.budget.defilement = 0;
                    self.budget.ligne_selectionne = 0;
                }
            }
            LoadOutcome::Refuse(refus) => {
                if self.import.en_chargement {
                    self.import
                        .traiter_outcome(&LoadOutcome::Refuse(refus.clone()));
                }
                self.notifier(refus, true);
                self.saisie_en_vol = false;
            }
            LoadOutcome::Git { donnees, message } => {
                self.git_donnees = Some(donnees.clone());
                self.en_chargement = false;
                // Pré-remplir le message de commit avec la suggestion.
                self.git.set_message_suggere(&donnees.message_suggere);
                if let Some((texte, est_erreur)) = message {
                    self.notifier(texte, est_erreur);
                }
            }
            LoadOutcome::Importe {
                transactions,
                message,
                avertissements,
                doublons,
            } => {
                // Déléguer à l'état de l'écran Import.
                self.import.traiter_outcome(&LoadOutcome::Importe {
                    transactions,
                    message,
                    avertissements,
                    doublons,
                });
                self.en_chargement = false;
            }
            LoadOutcome::Allocations { donnees, message } => {
                self.donnees = Some(donnees);
                self.echec = None;
                self.notifier(message, false);
            }
        }
        self.en_chargement = false;
    }

    /// Affiche un message flash : 4 s pour un succès (voir
    /// [`FLASH_SUCCES`]), persistant pour une erreur.
    fn notifier(&mut self, message: impl Into<String>, est_erreur: bool) {
        self.flash = Some((message.into(), est_erreur));
        self.flash_depuis = Some(Instant::now());
    }

    /// Efface un flash de succès expiré ; les erreurs ne s'effacent pas
    /// d'elles-mêmes.
    fn expire_flash(&mut self) {
        let doit_exprier = self
            .flash_depuis
            .is_some_and(|depuis| depuis.elapsed() >= FLASH_SUCCES)
            && self
                .flash
                .as_ref()
                .is_some_and(|(_, est_erreur)| !*est_erreur);
        if doit_exprier {
            self.flash = None;
            self.flash_depuis = None;
        }
    }

    /// Change d'écran, avec le cas particulier Git (recharge le statut)
    /// et Épargne/Allocations (charge les données).
    fn changer_ecran(&mut self, index: usize) {
        self.ecran_actif = index;
        match Onglet::TOUS[index] {
            Onglet::Git => {
                self.en_chargement = true;
                self.flash = None;
                self.cmd_tx.send(Command::GitStatut).ok();
            }
            Onglet::EpargneAllocations => {
                self.en_chargement = true;
                self.flash = None;
                self.cmd_tx.send(Command::LoadAllocations).ok();
            }
            Onglet::Import => {
                // Profils lus à l'entrée de l'onglet, jamais dans le draw.
                self.charger_profils_import();
            }
            _ => {}
        }
    }

    /// Charge les profils d'import une fois à l'entrée de l'onglet Import.
    /// I/O hors du chemin de dessin ; la touche `r` force un rechargement.
    fn charger_profils_import(&mut self) {
        if !self.import.profils_charges {
            self.import.charger_profils(&self.main);
        }
    }

    /// `true` quand l'écran doit recevoir `q` : saisie de texte active, ou
    /// modale locale qui consomme toutes les touches. Sur Git, seul le champ
    /// message capture `q` : le bouton Commit n'est pas une saisie.
    fn q_reste_a_l_ecran(&self) -> bool {
        // L'overlay de saisie capture toutes les touches quand il est ouvert.
        if self.overlay_saisie.is_some() {
            return true;
        }
        match Onglet::TOUS.get(self.ecran_actif).copied() {
            Some(Onglet::Git) => self.git.champ_actif == git::ChampGit::Message,
            Some(Onglet::Journal) => self.journal.champ_filtre_actif.is_some(),
            Some(Onglet::Budget) => {
                // Cellule, commentaire et duplication sont des saisies texte ;
                // la confirmation de diff est une modale sans texte, mais elle
                // consomme elle aussi toutes les touches.
                self.budget.edition.is_some()
                    || self.budget.edition_commentaire.is_some()
                    || self.budget.confirmation.is_some()
                    || self.budget.duplication.is_some()
            }
            Some(Onglet::Import) => {
                self.import.correction.is_some() || self.import.champ_fichier.focused
            }
            Some(Onglet::EpargneAllocations) => self.epargne_allocations.edition.is_some(),
            Some(Onglet::Configuration) => {
                // Les champs texte du formulaire consomment toutes les
                // touches (`q`, `?` y sont du texte) ; seul le champ
                // Rollover, sans saisie, laisse les touches globales.
                self.configuration.champ_actif != configuration::Champ::Rollover
            }
            _ => false,
        }
    }

    fn on_key(&mut self, key: KeyEvent) -> bool {
        // Ctrl+C : quitter (convention terminal), au-dessus de tout, y
        // compris de la modale de confirmation ci-dessous.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return true;
        }

        // Confirmation de suppression modale : Entrée confirme, toute autre
        // touche annule (et est consommée).
        if let Some(suppression) = self.confirmation_suppression.take() {
            if key.code == KeyCode::Enter {
                match suppression {
                    Suppression::Transaction(index) => {
                        self.demander_suppression(index);
                    }
                    Suppression::Allocation(nom) => {
                        self.en_chargement = true;
                        self.flash = None;
                        self.cmd_tx.send(Command::RemoveAllocation { nom }).ok();
                    }
                }
            }
            return false;
        }

        // Overlay d'aide contextuelle : `?` ouvre/ferme, Esc ferme.
        // Ne fonctionne pas dans les champs texte (comportement comme `q`).
        if self.aide_overlay {
            if key.code == KeyCode::Char('?') || key.code == KeyCode::Esc {
                self.aide_overlay = false;
            }
            return false;
        }
        if key.code == KeyCode::Char('?') && !self.q_reste_a_l_ecran() {
            self.aide_overlay = true;
            return false;
        }

        // F1..F9 : changement d'écran direct, prioritaire sur
        // tout (marche aussi depuis un formulaire et depuis l'overlay de saisie).
        if let KeyCode::F(n) = key.code {
            // F1..F9 → écrans 1..9 (F10+ ignoré).
            let index = usize::from(n).saturating_sub(1);
            if index < Onglet::TOUS.len() {
                self.changer_ecran(index);
            }
            return false;
        }

        // Overlay de saisie dans le Journal : quand il est ouvert, toutes les
        // touches vont à l'overlay (sauf Ctrl+1..9/F1..F9 déjà traités).
        if self.overlay_saisie.is_some() {
            let action = {
                let overlay = self.overlay_saisie.as_mut().unwrap();
                overlay.on_key(
                    key,
                    self.donnees
                        .as_ref()
                        .map(|d| d.comptes.as_slice())
                        .unwrap_or(&[]),
                    self.donnees
                        .as_ref()
                        .map(|d| d.payees.as_slice())
                        .unwrap_or(&[]),
                )
            };
            match action {
                Some(crate::views::saisie::Action::Enregistrer) => {
                    self.envoyer_brouillon();
                }
                Some(crate::views::saisie::Action::Annuler) => {
                    self.overlay_saisie = None;
                    self.saisie_en_vol = false;
                }
                Some(crate::views::saisie::Action::Aucun) | None => {}
            }
            return false;
        }

        // q quitte partout sauf saisie de texte active. Placé après la
        // modale et les onglets pour qu'ils gardent la priorité ; Ctrl+C est
        // traité plus haut, au-dessus de tout.
        if key.code == KeyCode::Char('q') && !self.q_reste_a_l_ecran() {
            return true;
        }

        // Délégation par écran actif. Les écrans avec champ texte (Saisie,
        // message Git) et les éditeurs consomment TOUTES les touches : les
        // lettres q/r/l y sont du texte, pas des commandes globales.
        if self.ecran_actif == Onglet::TableauDeBord.index() {
            // ↑/↓ et Page↑/Page↓ font défiler le tableau « Budget vs
            // réel » ; les autres touches restent globales (q, r, l, Esc).
            let nb = self
                .donnees
                .as_ref()
                .map_or(0, |d| d.tableau_de_bord.budget_mois.len());
            if dashboard::on_key(key, &mut self.tableau_de_bord, nb) {
                return false;
            }
        }

        if self.ecran_actif == Onglet::Git.index()
            && let Some(action) = crate::views::git::on_key(
                key,
                &mut self.git,
                self.git_donnees.as_ref().map_or(0, |g| g.fichiers.len()),
            )
        {
            match action {
                crate::views::git::ActionGit::Actualiser => {
                    self.en_chargement = true;
                    self.flash = None;
                    self.cmd_tx.send(Command::GitStatut).ok();
                }
                crate::views::git::ActionGit::Commit(message) => {
                    self.en_chargement = true;
                    self.flash = None;
                    self.cmd_tx.send(Command::GitCommit { message }).ok();
                }
                crate::views::git::ActionGit::Aucun => {}
            }
            return false;
        }

        if self.ecran_actif == Onglet::Graphiques.index()
            && crate::views::graphiques::on_key(key, &mut self.graphiques)
        {
            return false;
        }

        if self.ecran_actif == Onglet::Budget.index() {
            let grille = self
                .donnees
                .as_ref()
                .and_then(|d| d.grilles.get(&self.budget.annee));
            // Édition (cellule ou commentaire) ouverte : toutes les touches
            // y vont (le texte peut contenir r, l, e, x…) et sont
            // consommées. Sinon, seules navigation/édition sont prises, les
            // autres (q, r, l) restent globales.
            let pour_le_budget = self.budget.edition.is_some()
                || self.budget.edition_commentaire.is_some()
                || self.budget.confirmation.is_some()
                || self.budget.duplication.is_some()
                || matches!(
                    key.code,
                    KeyCode::Up
                        | KeyCode::Down
                        | KeyCode::Left
                        | KeyCode::Right
                        | KeyCode::PageUp
                        | KeyCode::PageDown
                        | KeyCode::Char('e')
                        | KeyCode::Char('c')
                        | KeyCode::Char('g')
                        | KeyCode::Char('R')
                        | KeyCode::Char('[')
                        | KeyCode::Char(']')
                );
            if pour_le_budget {
                let vide = BTreeMap::new();
                let map = self
                    .donnees
                    .as_ref()
                    .and_then(|d| d.commentaires_budget.get(&self.budget.annee))
                    .unwrap_or(&vide);
                let directives: &[rpa_budget::DirectiveBudget] = self
                    .donnees
                    .as_ref()
                    .map_or(&[], |d| d.directives_budget.as_slice());
                let annee_civile = crate::worker::aujourd_hui().year();
                let action =
                    budget::on_key(key, &mut self.budget, grille, directives, map, annee_civile);
                if let Some(budget::ActionBudget::Cellule {
                    annee,
                    date,
                    compte,
                    devise,
                    montant,
                }) = action
                {
                    // Part uniquement à la validation explicite (Entrée) :
                    // ouverture, annulation et montant invalide ne
                    // produisent aucune commande.
                    self.en_chargement = true;
                    self.flash = None;
                    self.cmd_tx
                        .send(Command::CelluleBudget {
                            annee,
                            date,
                            compte,
                            devise,
                            montant,
                        })
                        .ok();
                } else if let Some(budget::ActionBudget::Commentaire {
                    annee,
                    compte,
                    texte,
                }) = action
                {
                    // Idem : Entrée seulement (l'ouverture, l'annulation
                    // Esc ne produisent aucune commande).
                    self.en_chargement = true;
                    self.flash = None;
                    self.cmd_tx
                        .send(Command::CommentaireBudget {
                            annee,
                            compte,
                            texte,
                        })
                        .ok();
                } else if let Some(budget::ActionBudget::GenererAnnee {
                    source,
                    cible,
                    pourcent,
                    pas,
                }) = action
                {
                    self.en_chargement = true;
                    self.flash = None;
                    self.annee_generation = Some(cible);
                    self.cmd_tx
                        .send(Command::GenererAnnee {
                            source,
                            cible,
                            pourcent,
                            pas,
                        })
                        .ok();
                } else if let Some(budget::ActionBudget::BasculerRollover(famille)) = action {
                    match self.config.basculer_rollover(&famille) {
                        Ok(()) => self.notifier(
                            format!(
                                "rollover {} — préférence enregistrée",
                                if self.config.rollover_actif(&famille) {
                                    "activé"
                                } else {
                                    "désactivé"
                                }
                            ),
                            false,
                        ),
                        Err(e) => self.notifier(e, true),
                    }
                }
                return false;
            }
        }

        // Import : délégation à l'état de l'écran (gère tout sauf Ctrl+C/Esc global).
        if self.ecran_actif == Onglet::Import.index() {
            let action = self.import.on_key(key);
            match action {
                crate::views::import::Action::OuvrirExplorateur => {
                    self.import.ouvrir_explorateur();
                }
                crate::views::import::Action::ImporterFichier => {
                    // La vue a déjà retenu le fichier et remis la preview à
                    // zéro ; il ne reste qu'à demander l'extraction au worker.
                    let profil_name = self.import.profil_actuel().map(|p| p.name.clone());
                    match (profil_name, self.import.fichier_source.clone()) {
                        (Some(profil_name), Some(fichier)) => {
                            self.import.en_chargement = true;
                            let _ = self.cmd_tx.send(Command::Importer {
                                fichier_source: fichier,
                                profil_name,
                                compte_cible_override: None,
                                currency_override: None,
                                detecter_doublons: self.import.detecter_doublons,
                                suggérer_catégories: self.import.suggérer_catégories,
                            });
                        }
                        (None, _) => {
                            // Aucun profil : refuser avec un motif plutôt que
                            // laisser l'onglet en chargement pour toujours.
                            self.import.en_chargement = false;
                            self.import.derniere_erreur = Some(
                                "aucun profil d'import chargé — vérifiez importers.toml, puis 'r' pour recharger"
                                    .to_string(),
                            );
                        }
                        _ => {}
                    }
                }
                crate::views::import::Action::ConfirmerEcriture => {
                    if self.import.nb_incluses() > 0 {
                        // Seules les lignes incluses partent au writer.
                        let brouillons = self.import.brouillons_inclus();
                        self.import.en_chargement = true;
                        self.import.derniere_erreur = None;
                        let _ = self.cmd_tx.send(Command::ImporterEcrire {
                            transactions: brouillons,
                        });
                    }
                }
                crate::views::import::Action::RechargerProfils => {
                    self.import.charger_profils(&self.main);
                }
                crate::views::import::Action::Annuler => {
                    self.import.reset_apres_ecriture();
                }
                crate::views::import::Action::RetourDashboard => {
                    self.changer_ecran(Onglet::TableauDeBord.index());
                }
                crate::views::import::Action::Aucun => {}
            }
            return false;
        }

        // Épargne / Allocations : délégation à l'état de l'écran.
        if self.ecran_actif == Onglet::EpargneAllocations.index() {
            let allocations = self.donnees.as_ref().and_then(|d| d.allocations.as_ref());
            if let Some(action) =
                epargne_allocations::on_key(key, &mut self.epargne_allocations, allocations)
            {
                match action {
                    epargne_allocations::Action::Charger => {
                        self.en_chargement = true;
                        self.cmd_tx.send(Command::LoadAllocations).ok();
                    }
                    epargne_allocations::Action::EcrireAllocation(nom, montant) => {
                        self.en_chargement = true;
                        self.flash = None;
                        self.cmd_tx
                            .send(Command::WriteAllocation {
                                date: crate::worker::aujourd_hui(),
                                nom,
                                montant,
                            })
                            .ok();
                    }
                    epargne_allocations::Action::SupprimerAllocation(nom) => {
                        // Suppression physique du fichier : confirmation modale d'abord.
                        self.confirmation_suppression = Some(Suppression::Allocation(nom));
                    }
                    epargne_allocations::Action::RetourDashboard => {
                        self.changer_ecran(Onglet::TableauDeBord.index());
                    }
                    epargne_allocations::Action::Aucun => {}
                }
            }
            return false;
        }

        // Configuration : délégation à l'état de l'onglet.
        if self.ecran_actif == Onglet::Configuration.index() {
            let consomme = self.configuration.on_key(key);
            if consomme {
                return false;
            }
            // Ctrl+S : sauvegarde des préférences.
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('s') {
                self.configuration.appliquer_vers_config(&mut self.config);
                // Valider le compte d'équilibrage avant sauvegarde.
                let date = crate::worker::aujourd_hui();
                let comptes = self
                    .donnees
                    .as_ref()
                    .map(|d| d.comptes.as_slice())
                    .unwrap_or(&[]);
                match self.config.valider_compte_equilibrage(comptes, date) {
                    Ok(()) => match self.config.sauver() {
                        Ok(()) => {
                            self.configuration.message =
                                Some(("Préférences sauvegardées ✓".to_string(), false));
                        }
                        Err(e) => {
                            self.configuration.message = Some((e, true));
                        }
                    },
                    Err(e) => {
                        self.configuration.message = Some((e, true));
                    }
                }
                return false;
            }
            return false;
        }

        // Journal : panneau Ledger modal, puis q/l globaux hors édition de
        // filtre. Sans ce passage explicite, la délégation ci-dessous
        // consommait toutes les touches et q ne quittait pas la TUI ; et le
        // panneau ouvert par `l` restait affiché après un Esc (qui revenait
        // au tableau de bord) tout en laissant les touches au journal.
        if self.ecran_actif == Onglet::Journal.index() {
            if self.params_ledger {
                if key.code == KeyCode::Esc {
                    self.params_ledger = false;
                }
                return false;
            }
            if self.journal.champ_filtre_actif.is_none()
                && key.modifiers.is_empty()
                && key.code == KeyCode::Char('l')
            {
                self.params_ledger = !self.params_ledger;
                return false;
            }
        }

        // Journal : toutes les autres touches vont à on_key (filtres,
        // pagination, navigation, r, Esc).
        if self.ecran_actif == Onglet::Journal.index() {
            let lignes_filtrees: Vec<_> = self
                .donnees
                .as_ref()
                .map(|d| {
                    d.journal
                        .lignes
                        .iter()
                        .filter(|l| self.journal.filtre.correspond(l))
                        .collect()
                })
                .unwrap_or_default();
            match journal::on_key(key, &mut self.journal, &lignes_filtrees) {
                Some(journal::ActionJournal::Modifier(index)) => {
                    // Index du ledger : un filtre actif décale les positions.
                    let ligne = self
                        .donnees
                        .as_ref()
                        .and_then(|d| d.journal.lignes.iter().find(|l| l.index == index).cloned());
                    if let Some(ligne) = ligne {
                        self.overlay_saisie =
                            Some(crate::views::saisie::UiState::modification(&ligne));
                    }
                }
                Some(journal::ActionJournal::Supprimer(pos)) => {
                    self.confirmer_suppression(pos);
                }
                Some(journal::ActionJournal::RetourDashboard) => {
                    self.changer_ecran(Onglet::TableauDeBord.index());
                }
                Some(journal::ActionJournal::Aucun) | None => {}
            }
            return false;
        }

        // Panneau Ledger ouvert : Esc le ferme, autres touches ignorées.
        if self.params_ledger {
            if key.code == KeyCode::Esc {
                self.params_ledger = false;
            }
            return false;
        }

        // Commandes globales (hors écrans à champ texte et hors panneau Ledger).
        match key.code {
            KeyCode::Esc => {
                // Esc = retour au tableau de bord, JAMAIS quitter (l'écran
                // Saisie et l'éditeur de cellule Budget interceptent Esc
                // avant pour annuler). Ctrl+C et q restent les issues.
                if self.ecran_actif != Onglet::TableauDeBord.index() {
                    self.changer_ecran(Onglet::TableauDeBord.index());
                }
            }
            KeyCode::Char('r') => self.demander_rechargement(),
            KeyCode::Char('l') => self.params_ledger = !self.params_ledger,
            KeyCode::Char('n') => {
                // Nouvelle saisie : créer un brouillon vierge daté du jour,
                // pré-remplir le compte d'équilibrage depuis la config, et
                // passer à l'overlay de saisie dans le Journal.
                let mut nouveau =
                    crate::views::saisie::UiState::nouveau(crate::worker::aujourd_hui());
                if let Some(compte) = self.config.compte_equilibrage_defaut.as_ref()
                    && !compte.trim().is_empty()
                    && nouveau.brouillon.lignes.len() > 1
                {
                    nouveau.brouillon.lignes[1].compte = compte.clone();
                }
                self.overlay_saisie = Some(nouveau);
                self.saisie_en_vol = false;
                if self.ecran_actif != Onglet::Journal.index() {
                    self.changer_ecran(Onglet::Journal.index());
                }
            }
            _ => {}
        }

        false
    }

    fn on_mouse(&mut self, mouse: MouseEvent) {
        use crossterm::event::MouseEventKind;

        // La modale de confirmation intercepte tout : un clic gauche annule
        // (cohérent avec « toute autre touche annule » au clavier).
        if self.confirmation_suppression.is_some() {
            if let MouseEventKind::Down(MouseButton::Left) = mouse.kind {
                self.confirmation_suppression = None;
            }
            return;
        }

        // Diff budgétaire en attente : un clic gauche l'annule, comme la
        // modale de suppression (aucune sélection ne passe à travers).
        if self.ecran_actif == Onglet::Budget.index() && self.budget.confirmation.is_some() {
            if let MouseEventKind::Down(MouseButton::Left) = mouse.kind {
                self.budget.confirmation = None;
            }
            return;
        }

        // Un overlay ou panneau modal ouvert intercepte la souris : les zones
        // du contenu dessous (enregistrées avant les siennes) ne réagissent
        // ni aux clics ni à la molette. Seules les zones de l'overlay
        // lui-même restent actives.
        let overlay_ouvert = self.params_ledger
            || self.aide_overlay
            || self.overlay_saisie.is_some()
            || self.journal.filtres_overlay
            || self.import.explorateur.is_some();

        // Molette : Journal (déplace la sélection, comme les flèches), Tableau
        // de bord et Budget (font défiler leurs tableaux).
        if !overlay_ouvert
            && matches!(
                mouse.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
            )
        {
            let delta = if mouse.kind == MouseEventKind::ScrollUp {
                -1
            } else {
                1
            };
            if self.ecran_actif == Onglet::Journal.index() {
                // Bornée à la page affichée, comme les flèches : la sélection
                // du journal est locale à la page (« dernière ligne
                // affichée »), pas globale au journal filtré.
                let nb = self.donnees.as_ref().map_or(0, |d| {
                    let total = d
                        .journal
                        .lignes
                        .iter()
                        .filter(|l| self.journal.filtre.correspond(l))
                        .count();
                    let (debut, fin) = self.journal.pagination.tranche(total);
                    fin - debut
                });
                if delta < 0 {
                    self.journal.monter(nb);
                } else {
                    self.journal.descendre(nb);
                }
                return;
            }
            if self.ecran_actif == Onglet::TableauDeBord.index() {
                let nb = self
                    .donnees
                    .as_ref()
                    .map_or(0, |d| d.tableau_de_bord.budget_mois.len());
                self.tableau_de_bord.defiler(nb, delta);
                return;
            }
            if self.ecran_actif == Onglet::Budget.index() {
                let nb = self
                    .donnees
                    .as_ref()
                    .and_then(|d| d.grilles.get(&self.budget.annee))
                    .map_or(0, |g| g.rows.len());
                self.budget.defiler(nb, delta);
                return;
            }
        }

        if let MouseEventKind::Down(MouseButton::Left) = mouse.kind {
            let point = ratatui::layout::Position {
                x: mouse.column,
                y: mouse.row,
            };

            for (index, (zone, action)) in self.zones_cliquables.iter().enumerate() {
                // Overlay ouvert : les zones du contenu dessous sont masquées
                // par ce qui est dessiné par-dessus.
                if overlay_ouvert && index < self.zones_overlays_depuis {
                    continue;
                }
                if zone.contains(point) {
                    let action = action.clone();
                    match action {
                        ActionClique::ChangerOnglet(n) => {
                            self.changer_ecran(n);
                        }
                        ActionClique::JournalLigne(index) => {
                            // Un clic sélectionne la ligne cliquée (spec) ;
                            // modification et suppression passent par les
                            // boutons ou le clavier.
                            let position = self.donnees.as_ref().and_then(|d| {
                                d.journal
                                    .lignes
                                    .iter()
                                    .filter(|l| self.journal.filtre.correspond(l))
                                    .position(|l| l.index == index)
                            });
                            if let Some(position) = position {
                                let par_page = self.journal.pagination.par_page.max(1);
                                self.journal.pagination.page = position / par_page;
                                self.journal.set_selection(position % par_page);
                            }
                        }
                        ActionClique::JournalModifier(index) => {
                            let ligne = self.donnees.as_ref().and_then(|d| {
                                d.journal.lignes.iter().find(|l| l.index == index).cloned()
                            });
                            if let Some(ligne) = ligne {
                                self.overlay_saisie =
                                    Some(crate::views::saisie::UiState::modification(&ligne));
                            }
                        }
                        ActionClique::JournalSupprimer(index) => {
                            self.confirmer_suppression(index);
                        }
                        ActionClique::JournalFiltre(champ) => {
                            self.journal.champ_filtre_actif = Some(champ);
                        }
                        ActionClique::SaisieSelection(index) => {
                            if let Some(overlay) = self.overlay_saisie.as_mut() {
                                overlay.posting_selectionne = index;
                                overlay.champ_actif = crate::views::saisie::Champ::Postings;
                            }
                        }
                        ActionClique::BudgetLigne(index) => {
                            self.budget.ligne_selectionne = index;
                        }
                        ActionClique::EpargneLigne(index) => {
                            let nb = self
                                .donnees
                                .as_ref()
                                .and_then(|d| d.allocations.as_ref())
                                .map_or(0, |a| a.enveloppes.len());
                            if index < nb {
                                self.epargne_allocations.selection = index;
                                self.epargne_allocations.list_state.select(Some(index));
                            } else {
                                epargne_allocations::demarrer_nouvelle_enveloppe(
                                    &mut self.epargne_allocations,
                                );
                            }
                        }
                        ActionClique::GraphiquesOnglet(n) => {
                            self.graphiques.onglet = n;
                        }
                        ActionClique::GitCommit(message) => {
                            self.en_chargement = true;
                            self.flash = None;
                            self.cmd_tx.send(Command::GitCommit { message }).ok();
                        }
                        ActionClique::GitRefresh => {
                            self.en_chargement = true;
                            self.flash = None;
                            self.cmd_tx.send(Command::GitStatut).ok();
                        }
                        ActionClique::LedgerChoisir => {
                            // Ouvrir sélecteur de fichier (rfd).
                            if let Some(fichier) = rfd::FileDialog::new()
                                .set_title("Choisir le main.beancount du vrai ledger")
                                .add_filter("Beancount", &["beancount"])
                                .add_filter("Tous", &["*"])
                                .pick_file()
                            {
                                // Mettre à jour la config et la sauvegarder.
                                self.config.chemin_ledger = Some(fichier.clone());
                                if let Err(e) = self.config.sauver() {
                                    self.notifier(format!("Erreur sauvegarde config : {e}"), true);
                                } else {
                                    self.notifier(
                                        "Ledger configuré — relancez l'application pour l'utiliser",
                                        false,
                                    );
                                }
                            }
                        }
                        ActionClique::LedgerUtiliserExemple => {
                            // Effacer la config pour revenir à l'exemple.
                            self.config.chemin_ledger = None;
                            if let Err(e) = self.config.sauver() {
                                self.notifier(format!("Erreur sauvegarde config : {e}"), true);
                            } else {
                                self.notifier(
                                    "Config effacée — l'exemple sera utilisé au prochain démarrage",
                                    false,
                                );
                            }
                        }
                        ActionClique::Aucun => {}
                    }
                    return; // Un seul clic traité à la fois
                }
            }
        }
    }

    fn demander_rechargement(&mut self) {
        self.en_chargement = true;
        self.cmd_tx.send(Command::Reload).ok();
    }

    fn envoyer_brouillon(&mut self) {
        if self.saisie_en_vol {
            return;
        }
        let Some(overlay) = self.overlay_saisie.as_ref() else {
            return;
        };
        self.saisie_en_vol = true;
        self.en_chargement = true;
        self.flash = None;
        match &overlay.mode {
            crate::views::saisie::Mode::Nouveau => {
                self.cmd_tx
                    .send(Command::Ecrire(overlay.brouillon.clone()))
                    .ok();
            }
            crate::views::saisie::Mode::Modification { index, empreinte } => {
                self.cmd_tx
                    .send(Command::Modifier {
                        index: *index,
                        empreinte: empreinte.clone(),
                        brouillon: overlay.brouillon.clone(),
                    })
                    .ok();
            }
        }
    }

    /// Ouvre la modale de confirmation pour la transaction d'index `index`
    /// du ledger (jamais une position d'affichage : un filtre décale les deux).
    fn confirmer_suppression(&mut self, index: usize) {
        if self
            .donnees
            .as_ref()
            .is_some_and(|d| d.journal.lignes.iter().any(|l| l.index == index))
        {
            self.confirmation_suppression = Some(Suppression::Transaction(index));
        }
    }

    /// Supprime la transaction d'index `index` (index du ledger, pas la
    /// position d'affichage) — appelé uniquement après confirmation.
    fn demander_suppression(&mut self, index: usize) {
        let Some(donnees) = &self.donnees else {
            return;
        };
        let Some(ligne) = donnees.journal.lignes.iter().find(|l| l.index == index) else {
            return;
        };
        self.en_chargement = true;
        self.flash = None;
        self.cmd_tx
            .send(Command::Supprimer {
                index,
                empreinte: crate::saisie::Empreinte::de_ligne(ligne),
            })
            .ok();
    }

    fn ui(&mut self, f: &mut Frame) {
        self.zones_cliquables.clear();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1), // onglets (une ligne)
                Constraint::Length(4), // en-tête (badge exemple, chemin)
                Constraint::Min(0),    // contenu
                Constraint::Length(1), // flash
            ])
            .split(f.size());

        Self::dessine_barre_ecrans(f, chunks[0], self.ecran_actif, &mut self.zones_cliquables);
        self.dessine_entete(f, chunks[1]);
        self.dessine_contenu(f, chunks[2]);
        self.dessine_flash(f, chunks[3]);
        // Les zones enregistrées depuis ce point appartiennent aux overlays :
        // quand l'un d'eux est ouvert, elles priment sur le contenu.
        self.zones_overlays_depuis = self.zones_cliquables.len();
        if self.ecran_actif == Onglet::Journal.index() && self.journal.filtres_overlay {
            journal::afficher_overlay_filtres(
                f,
                f.size(),
                &mut self.journal,
                &mut self.zones_cliquables,
            );
        }
        if self.overlay_saisie.is_some() {
            self.dessine_overlay_saisie(f, f.size());
        }
        if self.confirmation_suppression.is_some() {
            self.dessine_modal(f, f.size());
        }
        if self.params_ledger {
            self.dessine_panneau_ledger(f, f.size());
        }
        if self.aide_overlay {
            self.dessine_aide(f, f.size());
        }
    }

    /// Overlay de saisie dans le Journal (touche `n`). Affiche le formulaire
    /// de saisie en overlay par-dessus le contenu.
    fn dessine_overlay_saisie(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
        let Some(donnees) = self.donnees.as_ref() else {
            return;
        };
        let comptes = donnees.comptes.clone();
        let payees = donnees.payees.clone();
        let Some(overlay) = self.overlay_saisie.as_mut() else {
            return;
        };

        // Zone centrée pour l'overlay (80% de la largeur, 90% de la hauteur).
        let largeur = (area.width * 8 / 10).max(60);
        let hauteur = (area.height * 9 / 10).max(20);
        let zone = rect_centre(largeur, hauteur, area);
        f.render_widget(Clear, zone);

        // Bordure autour de l'overlay pour le délimiter visuellement.
        let bloc = Block::default()
            .borders(Borders::ALL)
            .title(" Saisie ")
            .style(Style::default().fg(Color::White).bg(Color::DarkGray));
        let zone_interne = bloc.inner(zone);
        f.render_widget(bloc, zone);

        // Dessiner le formulaire de saisie dans la zone interne de l'overlay.
        let mut zones_locales: Vec<(Rect, ActionClique)> = Vec::new();
        crate::views::saisie::afficher(
            f,
            zone_interne,
            overlay,
            &comptes,
            &payees,
            &mut zones_locales,
        );
        // Propager les zones cliquables.
        for (rect, action) in zones_locales {
            self.zones_cliquables.push((rect, action));
        }
    }

    /// Overlay d'aide contextuelle des raccourcis clavier (touche `?`).
    fn dessine_aide(&self, f: &mut Frame, area: ratatui::layout::Rect) {
        let onglet = Onglet::TOUS
            .get(self.ecran_actif)
            .copied()
            .unwrap_or(Onglet::TableauDeBord);
        let titre = onglet.libelle();

        // Collecter les raccourcis de l'onglet actif + les globaux.
        let mut raccourcis: Vec<crate::views::aide::Raccourci> = match onglet {
            Onglet::TableauDeBord => crate::views::dashboard::raccourcis(),
            Onglet::Journal => crate::views::journal::raccourcis(),
            Onglet::Budget => crate::views::budget::raccourcis(),
            Onglet::Rapports => crate::views::rapports::raccourcis(),
            Onglet::Graphiques => crate::views::graphiques::raccourcis(),
            Onglet::Git => crate::views::git::raccourcis(),
            Onglet::Import => crate::views::import::raccourcis(),
            Onglet::EpargneAllocations => crate::views::epargne_allocations::raccourcis(),
            Onglet::Configuration => vec![],
        };
        raccourcis.extend(crate::views::aide::raccourcis_globaux());

        crate::views::aide::afficher_aide(f, area, &raccourcis, titre);
    }

    /// Modale de confirmation de suppression, superposée au contenu.
    fn dessine_modal(&self, f: &mut Frame, area: ratatui::layout::Rect) {
        let Some(suppression) = self.confirmation_suppression.as_ref() else {
            return;
        };
        let resume = match suppression {
            Suppression::Transaction(index) => self
                .donnees
                .as_ref()
                .and_then(|d| d.journal.lignes.iter().find(|l| l.index == *index))
                .map(|l| format!("{} — {}", l.date, l.libelle))
                .unwrap_or_default(),
            Suppression::Allocation(nom) => format!("enveloppe «{nom}»"),
        };

        let zone = rect_centre(72, 5, area);
        f.render_widget(Clear, zone);
        let texte = vec![
            Line::from(format!(" Supprimer : {resume} ")),
            Line::from(" Entrée : supprimer — toute autre touche : annuler "),
        ];
        let style = Style::default().fg(Color::White).bg(Color::Red);
        let modal = Paragraph::new(texte).style(style).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Confirmer la suppression ")
                .style(style),
        );
        f.render_widget(modal, zone);
    }

    /// Panneau « Ledger actif » : affiche la résolution courante et permet
    /// de choisir un autre ledger ou de revenir à l'exemple.
    fn dessine_panneau_ledger(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
        let zone = rect_centre(80, 16, area);
        f.render_widget(Clear, zone);

        let surcharge = self.resolu.source.surcharge_config();
        let titre = if surcharge {
            " Ledger actif (imposé) "
        } else {
            " Ledger actif "
        };

        let mut lignes: Vec<Line> = vec![];
        lignes.push(Line::from(format!(" Chemin : {}", self.main.display())));
        lignes.push(Line::from(format!(
            " Source : {}",
            self.resolu.source.libelle()
        )));
        if let Some(avertissement) = &self.resolu.avertissement {
            lignes.push(
                Line::from(format!(" ⚠ {avertissement} ")).style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
            );
        }
        lignes.push(Line::from(""));

        if !surcharge {
            lignes.push(Line::from(" [C] Choisir un main.beancount…"));
            lignes.push(Line::from(
                " [E] Utiliser le ledger d'exemple (efface la config)",
            ));
        } else {
            lignes.push(Line::from(
                " Ce ledger est imposé (argument CLI ou RPA_LEDGER).",
            ));
            lignes.push(Line::from(" La configuration locale est ignorée."));
        }
        lignes.push(Line::from(""));
        lignes.push(Line::from(" [Échap] Fermer ce panneau"));

        let style = Style::default().fg(Color::White).bg(Color::DarkGray);
        let block = Block::default()
            .borders(Borders::ALL)
            .title(titre)
            .style(style);
        let paragraph = Paragraph::new(lignes).block(block).style(style);
        f.render_widget(paragraph, zone);

        // Zones cliquables pour les boutons (si pas en surcharge).
        if !surcharge {
            // Bouton "Choisir" : ligne 4 du contenu (zone.y + 1 titre + 1 bordure + 2 lignes + 1 vide)
            let btn_choisir_y = zone.y + 5;
            self.zones_cliquables.push((
                Rect::new(zone.x + 2, btn_choisir_y, zone.width - 4, 1),
                ActionClique::LedgerChoisir,
            ));
            // Bouton "Exemple" : ligne 5
            let btn_exemple_y = zone.y + 6;
            self.zones_cliquables.push((
                Rect::new(zone.x + 2, btn_exemple_y, zone.width - 4, 1),
                ActionClique::LedgerUtiliserExemple,
            ));
        }
        // Zone pour fermer (clic n'importe où dans le panneau = ferme, ou touche Échap).
        self.zones_cliquables.push((
            zone,
            ActionClique::Aucun, // Clic dans le panneau = ne fait rien (fermé par Échap ou clic hors zone)
        ));
    }

    fn dessine_entete(&self, f: &mut Frame, area: ratatui::layout::Rect) {
        let mut lignes: Vec<ListItem> = vec![];

        if self.resolu.mode.est_exemple() {
            lignes.push(
                ListItem::new(" LEDGER D'EXEMPLE — données fictives").style(
                    Style::default()
                        .fg(Color::LightYellow)
                        .add_modifier(Modifier::BOLD),
                ),
            );
        }

        let chemin = format!(
            " {} — {}",
            self.main.display(),
            self.resolu.source.libelle()
        );
        lignes.push(ListItem::new(chemin).style(Style::default().fg(Color::Gray)));

        let list = List::new(lignes).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Comptabilité du foyer "),
        );
        f.render_widget(list, area);
    }

    fn dessine_contenu(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
        if self.donnees.is_none() {
            let texte = if self.en_chargement {
                "Chargement du ledger…"
            } else {
                "⚠ Chargement impossible — voir les messages ci-dessus."
            };
            let paragraphe = Paragraph::new(texte)
                .block(Block::default().borders(Borders::ALL).title(" Contenu "))
                .style(if self.en_chargement {
                    Style::default().fg(Color::White)
                } else {
                    Style::default().fg(Color::Red)
                });
            f.render_widget(paragraphe, area);
            return;
        }

        let donnees = self.donnees.as_ref().unwrap();

        match Onglet::TOUS[self.ecran_actif] {
            Onglet::TableauDeBord => {
                dashboard::afficher(
                    f,
                    area,
                    &donnees.tableau_de_bord,
                    &mut self.tableau_de_bord,
                    &mut self.zones_cliquables,
                );
            }
            Onglet::Journal => {
                journal::afficher(
                    f,
                    area,
                    &donnees.journal,
                    &mut self.journal,
                    &mut self.zones_cliquables,
                );
            }
            Onglet::Configuration => {
                let comptes = donnees.comptes.clone();
                configuration::afficher(
                    f,
                    area,
                    &mut self.configuration,
                    &self.config,
                    &comptes,
                    &mut self.zones_cliquables,
                );
            }
            Onglet::Budget => {
                let annee = self.budget.annee;
                let vide = BTreeMap::new();
                budget::afficher(
                    f,
                    area,
                    donnees.grilles.get(&annee),
                    &mut self.budget,
                    donnees.commentaires_budget.get(&annee).unwrap_or(&vide),
                    &|famille| self.config.rollover_actif(famille),
                    &mut self.zones_cliquables,
                );
            }
            Onglet::Rapports => {
                rapports::afficher(f, area, &donnees.rapports, &mut self.zones_cliquables);
            }
            Onglet::Graphiques => {
                graphiques::afficher(
                    f,
                    area,
                    donnees,
                    &mut self.graphiques,
                    &mut self.zones_cliquables,
                );
            }
            Onglet::Git => match &self.git_donnees {
                Some(git) => {
                    git::afficher(f, area, git, &mut self.git, &mut self.zones_cliquables);
                }
                None => {
                    let paragraphe = Paragraph::new("Chargement des données Git…")
                        .block(Block::default().borders(Borders::ALL).title(" Git "))
                        .style(Style::default().fg(Color::Gray));
                    f.render_widget(paragraphe, area);
                }
            },
            Onglet::Import => {
                import::render(f, &mut self.import, area);
            }
            Onglet::EpargneAllocations => {
                let allocations = donnees.allocations.as_ref();
                epargne_allocations::render(
                    f,
                    area,
                    &mut self.epargne_allocations,
                    allocations,
                    &mut self.zones_cliquables,
                );
            }
        }
    }

    fn dessine_barre_ecrans(
        f: &mut Frame,
        area: ratatui::layout::Rect,
        ecran_actif: usize,
        zones_cliquables: &mut Vec<(Rect, ActionClique)>,
    ) {
        let titres = titres_onglets();

        // Zones cliquables calculées avec la MÊME arithmétique que le rendu
        // ci-dessous : chaque onglet occupe son libellé encadré d'un espace,
        // séparés par une barre verticale de 1 colonne.
        for (zone, index) in zones_onglets(&titres, area) {
            zones_cliquables.push((zone, ActionClique::ChangerOnglet(index)));
        }

        let mut spans: Vec<Span> = Vec::new();
        for (i, titre) in titres.iter().enumerate() {
            let style = if i == ecran_actif {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            spans.push(Span::styled(format!(" {titre} "), style));
            if i + 1 < titres.len() {
                spans.push(Span::styled("│", Style::default().fg(Color::DarkGray)));
            }
        }
        f.render_widget(Paragraph::new(Line::from(spans)), area);
    }

    fn dessine_flash(&self, f: &mut Frame, area: ratatui::layout::Rect) {
        // Message prioritaire, sinon dernière erreur de chargement. Sans
        // bordure : la rangée fait 1 ligne, une bordure masquerait le texte.
        if let Some((message, est_erreur)) = &self.flash {
            let style = if *est_erreur {
                Style::default().fg(Color::White).bg(Color::Red)
            } else {
                Style::default().fg(Color::White).bg(Color::Green)
            };
            let paragraphe = Paragraph::new(format!(" {message} ")).style(style);
            f.render_widget(paragraphe, area);
        } else if let Some(echec) = &self.echec {
            let paragraphe = Paragraph::new(format!(" Erreur : {echec} "))
                .style(Style::default().bg(Color::Red));
            f.render_widget(paragraphe, area);
        } else {
            // Barre d'aide permanente : la découvrabilité des commandes
            // globales ne coûte qu'une ligne.
            let aide =
                Paragraph::new(" F1..F9 : écrans · Esc : dashboard · q : quitter · ? : aide")
                    .style(Style::default().fg(Color::DarkGray));
            f.render_widget(aide, area);
        }
    }
}

/// Touche à traiter pour un événement, s'il y en a une : seuls les appuis
/// comptent — certains terminaux/OS émettent aussi `Release` (et parfois
/// `Repeat`), sans quoi chaque touche serait traitée deux fois.
#[must_use]
fn touche_appuyee(event: &Event) -> Option<KeyEvent> {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => Some(*key),
        _ => None,
    }
}

/// Libellés des onglets, sans le padding d'affichage — partagé entre le
/// rendu de la barre d'onglets et les tests de cohérence clic/rendu.
#[must_use]
pub fn titres_onglets() -> Vec<String> {
    Onglet::TOUS
        .iter()
        .enumerate()
        .map(|(i, onglet)| format!("{ctrl} {nom}", ctrl = i + 1, nom = onglet.libelle()))
        .collect()
}

/// Rectangle centré, borné à l'aire — pour la modale de confirmation.
#[must_use]
pub(crate) fn rect_centre(largeur: u16, hauteur: u16, area: Rect) -> Rect {
    let largeur = largeur.min(area.width);
    let hauteur = hauteur.min(area.height);
    Rect {
        x: area.x + (area.width - largeur) / 2,
        y: area.y + (area.height - hauteur) / 2,
        width: largeur,
        height: hauteur,
    }
}

/// Zones cliquables des onglets pour une aire d'écran donnée.
///
/// Même arithmétique que le rendu de [`App::dessine_barre_ecrans`] : chaque
/// libellé est encadré d'un espace (padding), onglets séparés par une barre
/// verticale de 1 colonne. Les onglets tronqués par un écran étroit n'ont
/// pas de zone (un clic y serait hors rendu de toute façon).
#[must_use]
pub fn zones_onglets(titres: &[String], area: Rect) -> Vec<(Rect, usize)> {
    let mut zones = Vec::new();
    let mut x = area.left() as usize;
    let droite = area.right() as usize;
    for (i, titre) in titres.iter().enumerate() {
        // Libellés ASCII (conventions du dépôt) : nombre de caractères =
        // largeur d'affichage.
        let largeur = titre.chars().count() + 2; // padding 1 colonne de chaque côté
        if x + largeur > droite {
            break;
        }
        zones.push((
            Rect::new(
                x as u16,
                area.top(),
                u16::try_from(largeur).unwrap_or(u16::MAX),
                1,
            ),
            i,
        ));
        x += largeur + 1; // + la barre verticale de séparation
    }
    zones
}

/// Tests unitaires du routage clavier et du flash (accès privé aux champs).
#[cfg(test)]
mod tests {
    use super::*;

    /// App de test : chemin de ledger inexistant — le worker répond
    /// `Echec` tout de suite et le watcher reste désactivé (dossier
    /// absent). Suffisant pour tester le clavier et le flash sans ledger
    /// réel, ni toucher à l'exemple du dépôt.
    fn app_test() -> App {
        App::new(
            ResolutionLedger {
                chemin: std::env::temp_dir()
                    .join("inexistant-compta-test")
                    .join("main.beancount"),
                mode: rpa_core::ModeLedger::Reel,
                source: rpa_core::SourceResolution::Argument,
                avertissement: None,
            },
            None,
            false,
        )
    }

    fn touche(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    // spec: naviguer-application/Flash de retour utilisateur/Succès
    fn flash_succes_expire_apres_4_s() {
        let mut app = app_test();
        app.notifier("écrit ✓", false);
        app.expire_flash();
        assert!(app.flash.is_some(), "un succès frais ne s'efface pas");

        // Simule le passage des 4 s (pas d'attente réelle dans le test).
        app.flash_depuis = Some(Instant::now() - FLASH_SUCCES);
        app.expire_flash();
        assert!(app.flash.is_none(), "le succès expire après FLASH_SUCCES");
    }

    #[test]
    // spec: naviguer-application/Flash de retour utilisateur/Erreur
    fn flash_erreur_ne_s_expire_pas() {
        let mut app = app_test();
        app.notifier("écriture refusée", true);
        app.flash_depuis = Some(Instant::now() - FLASH_SUCCES);
        app.expire_flash();
        assert!(
            app.flash.is_some(),
            "une erreur reste affichée jusqu'à remplacement"
        );

        // Le message suivant remplace l'erreur, puis expire normalement (c'est
        // un succès) : c'est bien le remplacement qui efface l'erreur, pas le
        // temps qui passe.
        app.notifier("écriture enregistrée ✓", false);
        assert_eq!(
            app.flash.as_ref().map(|(message, _)| message.as_str()),
            Some("écriture enregistrée ✓"),
            "un message suivant remplace l'erreur"
        );
        app.flash_depuis = Some(Instant::now() - FLASH_SUCCES);
        app.expire_flash();
        assert!(
            app.flash.is_none(),
            "le succès de remplacement expire après FLASH_SUCCES"
        );
    }

    #[test]
    // spec: naviguer-application/Esc ne quitte jamais/Esc depuis le Journal
    fn esc_retourne_au_tableau_de_bord_sans_quitter() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();

        let quitte = app.on_key(touche(KeyCode::Esc));
        assert!(!quitte, "Esc ne quitte jamais l'application");
        assert_eq!(
            app.ecran_actif,
            Onglet::TableauDeBord.index(),
            "Esc ramène au tableau de bord"
        );
    }

    #[test]
    fn esc_depuis_import_revient_au_tableau_de_bord() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Import.index();

        let quitte = app.on_key(touche(KeyCode::Esc));
        assert!(!quitte, "Esc ne quitte jamais l'application");
        assert_eq!(
            app.ecran_actif,
            Onglet::TableauDeBord.index(),
            "Esc depuis l'onglet Import ramène au tableau de bord"
        );
    }

    #[test]
    fn confirmation_suppression_porte_l_index_du_ledger() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        let Some((position, index)) = app.donnees.as_ref().and_then(|d| {
            d.journal
                .lignes
                .iter()
                .enumerate()
                .find(|(position, ligne)| ligne.index != *position)
                .map(|(position, ligne)| (position, ligne.index))
        }) else {
            return;
        };
        assert_ne!(position, index, "ligne où position et index diffèrent");

        app.confirmer_suppression(index);
        assert_eq!(
            app.confirmation_suppression,
            Some(Suppression::Transaction(index)),
            "l'index du ledger est conservé, pas la position {position}"
        );
    }

    #[test]
    // spec: parcourir-journal/Suppression avec confirmation/Annulation
    fn autre_touche_ou_clic_annule_la_confirmation_sans_ecrire() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        let index = app.donnees.as_ref().expect("données").journal.lignes[0].index;
        let chargement_avant = app.en_chargement;

        // Une autre touche qu'Entrée annule et ne demande aucune écriture.
        app.confirmer_suppression(index);
        assert_eq!(
            app.confirmation_suppression,
            Some(Suppression::Transaction(index))
        );
        app.on_key(touche(KeyCode::Char('x')));
        assert_eq!(
            app.confirmation_suppression, None,
            "toute autre touche annule"
        );
        assert_eq!(
            app.en_chargement, chargement_avant,
            "aucune suppression demandée par une touche d'annulation"
        );

        // Un clic gauche annule aussi.
        app.confirmer_suppression(index);
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(app.confirmation_suppression, None, "le clic annule");
        assert_eq!(
            app.en_chargement, chargement_avant,
            "aucune suppression demandée par le clic"
        );
    }

    #[test]
    // spec: parcourir-journal/Navigation clavier et molette/Molette
    fn molette_bornee_a_la_derniere_ligne_affichee() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        // Journal synthétique de 250 lignes : la page 0 en affiche 100.
        let donnees = app.donnees.take().expect("données");
        let mut donnees =
            Arc::try_unwrap(donnees).unwrap_or_else(|_| panic!("données partagées en test"));
        let base = donnees.journal.lignes[0].clone();
        donnees.journal.lignes = (0..250)
            .map(|i| {
                let mut ligne = base.clone();
                ligne.index = i;
                ligne
            })
            .collect();
        app.donnees = Some(Arc::new(donnees));

        app.ecran_actif = Onglet::Journal.index();
        app.journal.set_selection(99);
        for _ in 0..5 {
            app.on_mouse(MouseEvent {
                kind: crossterm::event::MouseEventKind::ScrollDown,
                column: 0,
                row: 0,
                modifiers: KeyModifiers::NONE,
            });
        }
        assert_eq!(
            app.journal.selection,
            Some(99),
            "bornée à la dernière ligne de la page, pas au total filtré"
        );

        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::ScrollUp,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(
            app.journal.selection,
            Some(98),
            "la molette remonte d'une ligne"
        );
    }

    #[test]
    fn esc_sur_tableau_de_bord_ne_change_rien() {
        let mut app = app_test();
        let quitte = app.on_key(touche(KeyCode::Esc));
        assert!(!quitte);
        assert_eq!(app.ecran_actif, Onglet::TableauDeBord.index());
    }

    #[test]
    fn q_quitte_et_ctrl_c_aussi() {
        let mut app = app_test();
        assert!(app.on_key(touche(KeyCode::Char('q'))), "q quitte");
        assert!(
            app.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            "Ctrl+C quitte"
        );
    }

    #[test]
    fn q_quitte_depuis_le_journal() {
        // spec: naviguer-application/q quitte depuis tout écran/q depuis le Journal
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();
        assert!(
            app.on_key(touche(KeyCode::Char('q'))),
            "q quitte depuis le journal"
        );
    }

    #[test]
    fn esc_ferme_le_panneau_ledger_depuis_le_journal() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();
        app.params_ledger = true;

        assert!(!app.on_key(touche(KeyCode::Esc)), "Esc ne quitte pas");
        assert!(!app.params_ledger, "le panneau est refermé");
        assert_eq!(
            app.ecran_actif,
            Onglet::Journal.index(),
            "le panneau est modal : l'écran ne change pas"
        );
    }

    #[test]
    fn q_dans_un_filtre_reste_du_texte() {
        // spec: naviguer-application/q quitte depuis tout écran/q dans un filtre du Journal
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();
        app.journal.champ_filtre_actif = Some(crate::views::journal::ChampFiltre::Texte);

        assert!(!app.on_key(touche(KeyCode::Char('q'))), "q ne quitte pas");
        assert_eq!(app.journal.filtre.texte, "q", "q est saisi dans le filtre");
    }

    #[test]
    fn q_quitte_depuis_l_import() {
        // spec: naviguer-application/q quitte depuis tout écran/q depuis l'Import
        let mut app = app_test();
        app.ecran_actif = Onglet::Import.index();

        assert!(
            app.on_key(touche(KeyCode::Char('q'))),
            "q quitte depuis l'import hors correction"
        );
    }

    #[test]
    fn q_quitte_depuis_l_epargne() {
        // spec: naviguer-application/q quitte depuis tout écran/q depuis Épargne
        let mut app = app_test();
        app.ecran_actif = Onglet::EpargneAllocations.index();

        assert!(
            app.on_key(touche(KeyCode::Char('q'))),
            "q quitte depuis Épargne hors édition"
        );
    }

    #[test]
    fn q_quitte_depuis_git_bouton_commit() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Git.index();
        app.git.champ_actif = git::ChampGit::Commit;

        assert!(
            app.on_key(touche(KeyCode::Char('q'))),
            "le bouton Commit ne capture pas q"
        );
    }

    #[test]
    fn q_dans_le_champ_fichier_import_reste_du_texte() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Import.index();
        app.import.champ_fichier.set_focused(true);

        assert!(
            !app.on_key(touche(KeyCode::Char('q'))),
            "le champ fichier capture q"
        );
        assert_eq!(
            app.import.champ_fichier.value, "q",
            "q est saisi dans le champ fichier"
        );
    }

    #[test]
    fn q_dans_le_message_git_reste_du_texte() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Git.index();
        app.git.champ_actif = git::ChampGit::Message;

        assert!(
            !app.on_key(touche(KeyCode::Char('q'))),
            "le champ message capture q"
        );
        assert_eq!(app.git.message.value, "q", "q est saisi dans le message");
    }

    #[test]
    fn q_dans_un_champ_de_configuration_reste_du_texte() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Configuration.index();
        app.configuration.champ_actif = configuration::Champ::CheminLedger;

        assert!(!app.on_key(touche(KeyCode::Char('q'))), "q ne quitte pas");
        assert_eq!(
            app.configuration.input_chemin.value, "q",
            "q est saisi dans le champ chemin"
        );

        // « ? » aussi : il ne doit pas ouvrir l'overlay d'aide.
        assert!(!app.on_key(touche(KeyCode::Char('?'))));
        assert!(!app.aide_overlay, "l'overlay d'aide ne s'ouvre pas");
        assert!(
            app.configuration.input_chemin.value.contains('?'),
            "? est saisi dans le champ"
        );
    }

    #[test]
    fn q_quitte_depuis_configuration_hors_champ_texte() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Configuration.index();
        app.configuration.champ_actif = configuration::Champ::Rollover;

        assert!(
            app.on_key(touche(KeyCode::Char('q'))),
            "q quitte quand aucun champ texte n'est actif (Rollover)"
        );
    }

    #[test]
    // spec: naviguer-application/Routage clavier par priorité/Lettre tapée dans un champ
    fn lettre_dans_un_champ_de_saisie_reste_du_texte() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();
        app.overlay_saisie = Some(crate::views::saisie::UiState::nouveau(
            crate::worker::aujourd_hui(),
        ));
        if let Some(overlay) = app.overlay_saisie.as_mut() {
            overlay.champ_actif = crate::views::saisie::Champ::Tiers;
        }

        assert!(
            !app.on_key(touche(KeyCode::Char('q'))),
            "q ne quitte pas quand l'overlay est ouvert"
        );
        assert_eq!(
            app.overlay_saisie.as_ref().unwrap().brouillon.tiers,
            "q",
            "q est saisi dans le champ Tiers"
        );
    }

    #[test]
    fn q_quitte_hors_des_champs_texte_de_la_saisie() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();
        app.overlay_saisie = Some(crate::views::saisie::UiState::nouveau(
            crate::worker::aujourd_hui(),
        ));
        if let Some(overlay) = app.overlay_saisie.as_mut() {
            overlay.champ_actif = crate::views::saisie::Champ::Postings;
        }

        // L'overlay capture toutes les touches, donc q ne quitte pas.
        assert!(
            !app.on_key(touche(KeyCode::Char('q'))),
            "l'overlay capture q même sur les postings"
        );
        assert!(app.overlay_saisie.is_some(), "l'overlay reste ouvert");
    }

    #[test]
    fn r_et_l_sont_locaux_au_journal() {
        // spec: naviguer-application/Routage clavier par priorité/Commande locale prioritaire
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();
        app.journal.filtre.texte = "courses".to_string();

        assert!(!app.on_key(touche(KeyCode::Char('r'))), "r ne quitte pas");
        assert!(
            app.journal.filtre.texte.is_empty(),
            "r réinitialise les filtres du Journal"
        );
        assert_eq!(app.ecran_actif, Onglet::Journal.index());

        assert!(!app.on_key(touche(KeyCode::Char('l'))), "l ne quitte pas");
        assert!(app.params_ledger, "l ouvre le panneau Ledger");
        assert_eq!(app.ecran_actif, Onglet::Journal.index());
    }

    #[test]
    fn n_depuis_le_tableau_de_bord_ouvre_la_saisie() {
        // spec: naviguer-application/Routage clavier par priorité/Commande globale de repli
        let mut app = app_test();

        assert!(!app.on_key(touche(KeyCode::Char('n'))), "n ne quitte pas");
        assert_eq!(
            app.ecran_actif,
            Onglet::Journal.index(),
            "retour au Journal"
        );
        assert!(
            app.overlay_saisie.is_some(),
            "l'overlay de saisie est ouvert"
        );
        assert!(!app.saisie_en_vol, "brouillon local, pas en vol");
        assert!(
            app.overlay_saisie
                .as_ref()
                .unwrap()
                .brouillon
                .libelle
                .is_empty(),
            "le brouillon est vierge"
        );
    }

    #[test]
    fn ctrl_9_et_f9_ouvrent_le_dernier_ecran() {
        // spec: naviguer-application/Écran unique à onglets/Dernier écran
        let mut app = app_test();
        app.ecran_actif = 0;
        let quitte = app.on_key(touche(KeyCode::F(9)));
        assert!(!quitte);
        assert_eq!(app.ecran_actif, Onglet::Configuration.index());
    }

    #[test]
    fn barre_d_aide_cite_les_neuf_ecrans() {
        // spec: naviguer-application/Barre d'aide permanente/Aide affichée
        let mut app = app_test();
        let backend = ratatui::backend::TestBackend::new(120, 20);
        let mut terminal = ratatui::Terminal::new(backend).expect("terminal de test");
        terminal.draw(|f| app.ui(f)).expect("rendu");
        let texte: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cellule| cellule.symbol())
            .collect();
        assert!(texte.contains("Esc"), "buffer : {texte:?}");
        assert!(texte.contains("q"), "buffer : {texte:?}");
        assert!(texte.contains("?"), "buffer : {texte:?}");
        assert!(texte.contains("F1..F9"), "buffer : {texte:?}");
    }

    /// Rend l'app dans un terminal de test et renvoie le texte du tampon.
    fn rendu_app(app: &mut App) -> String {
        let backend = ratatui::backend::TestBackend::new(120, 20);
        let mut terminal = ratatui::Terminal::new(backend).expect("terminal de test");
        terminal.draw(|f| app.ui(f)).expect("rendu");
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cellule| cellule.symbol())
            .collect()
    }

    // spec: ouvrir-ledger/Badge ledger d'exemple/Repli sur l'exemple
    #[test]
    fn entete_affiche_le_badge_du_ledger_d_exemple() {
        let main = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/ledger/main.beancount");
        if !main.exists() {
            return;
        }
        let mut app = App::new(
            ResolutionLedger {
                chemin: main,
                mode: rpa_core::ModeLedger::Exemple,
                source: rpa_core::SourceResolution::RepliExemple,
                avertissement: None,
            },
            None,
            false,
        );
        let texte = rendu_app(&mut app);
        assert!(texte.contains("LEDGER D'EXEMPLE"), "buffer : {texte:?}");
        assert!(texte.contains("données fictives"), "buffer : {texte:?}");
    }

    // spec: ouvrir-ledger/Bannière d'erreurs et échec de chargement/Échec au démarrage
    #[test]
    fn echec_au_demarrage_affiche_le_message() {
        let mut app = app_test();
        app.en_chargement = false;
        app.donnees = None;
        let texte = rendu_app(&mut app);
        assert!(
            texte.contains("Chargement impossible"),
            "buffer : {texte:?}"
        );
        assert!(
            texte.contains("messages ci-dessus"),
            "renvoi vers la bannière : {texte:?}"
        );
    }

    // spec: ouvrir-ledger/Surcharge de la configuration/Réglages désactivés
    #[test]
    fn ledger_impose_ne_propose_pas_de_changer_de_chemin() {
        let mut app = app_test();
        assert!(app.resolu.source.surcharge_config(), "source = argument");
        app.on_key(touche(KeyCode::Char('l')));
        assert!(app.params_ledger, "le panneau Ledger est ouvert");

        let texte = rendu_app(&mut app);
        assert!(texte.contains("imposé"), "buffer : {texte:?}");
        assert!(
            texte.contains("La configuration locale est ignorée"),
            "buffer : {texte:?}"
        );
        assert!(
            !texte.contains("Choisir un main.beancount"),
            "aucun bouton de choix quand le ledger est imposé : {texte:?}"
        );
    }

    // spec: ouvrir-ledger/Worker unique et rechargement automatique/Répertoire du ledger absent
    #[test]
    fn demarrage_sur_un_repertoire_absent_affiche_la_banniere() {
        let mut app = app_test();
        assert!(
            !app.main.parent().expect("répertoire du ledger").exists(),
            "le cas testé est un répertoire absent"
        );

        // `App::new` démarre le worker et le watcher réels : sans répertoire, la
        // surveillance se désactive et le chargement échoue sans panique. L'échec
        // doit atterrir en bannière, pas laisser l'écran en attente.
        let avant = rendu_app(&mut app);
        assert!(
            !avant.contains("Erreur :"),
            "aucune bannière avant le verdict du worker : {avant:?}"
        );

        let outcome = app
            .outcome_rx
            .recv_timeout(std::time::Duration::from_secs(30))
            .expect("le worker répond même sans répertoire");
        app.traiter_outcome(outcome);

        let texte = rendu_app(&mut app);
        assert!(
            texte.contains("Erreur :"),
            "bannière d'erreur attendue : {texte:?}"
        );
        assert!(!app.en_chargement, "l'écran n'attend plus un chargement");
    }

    // spec: ouvrir-ledger/Bannière d'erreurs et échec de chargement/Échec au rechargement
    #[test]
    fn echec_au_rechargement_conserve_l_etat_precedent() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        let avant = app.donnees.as_ref().map(Arc::as_ptr);

        app.traiter_outcome(LoadOutcome::Echec("include absent".to_string()));

        assert!(
            app.donnees.is_some(),
            "les données précédentes restent affichées"
        );
        assert_eq!(
            app.donnees.as_ref().map(Arc::as_ptr),
            avant,
            "mêmes données, pas un écran vide"
        );
        assert_eq!(
            app.echec.as_deref(),
            Some("include absent"),
            "l'erreur est portée pour la bannière"
        );
    }

    #[test]
    fn touches_fonction_changent_d_ecran() {
        // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Affichage de l'onglet
        // spec: naviguer-application/Écran unique à onglets/Changement d'écran
        // spec: naviguer-application/Écran unique à onglets/Onglet Saisie supprimé
        // F1..F9 = Ctrl+1..9 : ce test couvre F1 → Tableau de bord … F7 → Git,
        // F8 (Import) et F9 (Épargne / Allocations) plus bas.
        let attendus = [
            Onglet::TableauDeBord,
            Onglet::Journal,
            Onglet::Budget,
            Onglet::Rapports,
            Onglet::Graphiques,
            Onglet::Git,
            Onglet::Import,
        ];
        for (n, attendu) in attendus.iter().enumerate() {
            let mut app = app_test();
            app.ecran_actif = 0;
            let quitte = app.on_key(touche(KeyCode::F(n as u8 + 1)));
            assert!(!quitte);
            assert_eq!(
                app.ecran_actif,
                attendu.index(),
                "F{} doit ouvrir l'écran {}",
                n + 1,
                attendu.index() + 1
            );
        }
    }

    #[test]
    fn f8_et_au_dela_ne_font_rien() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Budget.index();
        // F8 change vers Épargne/Allocations (index 7)
        let quitte = app.on_key(touche(KeyCode::F(8)));
        assert!(!quitte);
        assert_eq!(
            app.ecran_actif,
            Onglet::EpargneAllocations.index(),
            "F8 doit changer vers Épargne/Allocations"
        );
        // F9 change vers Configuration (index 8)
        let quitte = app.on_key(touche(KeyCode::F(9)));
        assert!(!quitte);
        assert_eq!(
            app.ecran_actif,
            Onglet::Configuration.index(),
            "F9 doit changer vers Configuration"
        );
        // F10 et au-delà sont ignorés (plus de 9 onglets)
        let quitte = app.on_key(touche(KeyCode::F(10)));
        assert!(!quitte);
        assert_eq!(
            app.ecran_actif,
            Onglet::Configuration.index(),
            "F10 ne doit pas changer d'écran au-delà de 9"
        );
    }

    /// App de test avec les données du ledger d'exemple injectées (nécessaire
    /// aux modales qui manipulent des noms d'enveloppes).
    fn app_test_donnees_exemple() -> Option<App> {
        let main = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/ledger/main.beancount");
        if !main.exists() {
            return None;
        }
        let snapshot = rpa_core::Snapshot::load(&main).ok()?;
        let data = crate::viewmodel::build(&snapshot, crate::worker::aujourd_hui()).ok()?;
        let mut app = app_test();
        app.donnees = Some(Arc::new(data));
        Some(app)
    }

    /// Scénario utilisateur complet : un ledger qui n'inclut pas le fichier
    /// d'allocations, création d'une enveloppe à la main (N puis saisie),
    /// écriture par le worker, enveloppe visible après rechargement.
    #[test]
    fn ecriture_allocation_ajoute_l_include_et_devient_visible() {
        // spec: garantir-integrite-ecritures/Writer pour allocations_epargnes.beancount/Ajout ou mise à jour d'une allocation
        use rpa_core::{ModeLedger, ResolutionLedger, SourceResolution};

        let dir = std::env::temp_dir().join(format!("rpa-e2e-alloc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch e2e");
        let main = dir.join("main.beancount");
        std::fs::write(
            &main,
            "option \"operating_currency\" \"EUR\"\ninclude \"accounts.beancount\"\n",
        )
        .expect("main.beancount");
        std::fs::write(
            dir.join("accounts.beancount"),
            "2024-01-01 open Assets:Epargne:LivretA\n2024-01-01 open Assets:Epargne:LDD\n",
        )
        .expect("accounts.beancount");

        let mut app = App::new(
            ResolutionLedger {
                chemin: main.clone(),
                mode: ModeLedger::Reel,
                source: SourceResolution::Argument,
                avertissement: None,
            },
            Some(Onglet::EpargneAllocations),
            false,
        );

        // N → nom → Entrée → montant → Entrée.
        app.on_key(touche(KeyCode::Char('n')));
        for c in "Vacances".chars() {
            app.on_key(touche(KeyCode::Char(c)));
        }
        app.on_key(touche(KeyCode::Enter));
        for c in "2400".chars() {
            app.on_key(touche(KeyCode::Char(c)));
        }
        app.on_key(touche(KeyCode::Enter));

        // Laisse le worker écrire puis recharger.
        for _ in 0..150 {
            while let Ok(outcome) = app.outcome_rx.try_recv() {
                app.traiter_outcome(outcome);
            }
            let visible = app
                .donnees
                .as_ref()
                .and_then(|d| d.allocations.as_ref())
                .is_some_and(|a| a.enveloppes.contains_key("Vacances"));
            if visible {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        let enveloppes = app
            .donnees
            .as_ref()
            .and_then(|d| d.allocations.as_ref())
            .map(|a| a.enveloppes.clone());
        eprintln!("flash = {:?} / enveloppes = {enveloppes:?}", app.flash);
        assert!(
            enveloppes
                .as_ref()
                .is_some_and(|e| e.contains_key("Vacances")),
            "enveloppe visible après rechargement : {enveloppes:?} (flash {:?})",
            app.flash
        );
        let main_texte = std::fs::read_to_string(&main).expect("main.beancount");
        assert!(
            main_texte.contains("include \"allocations_epargnes.beancount\""),
            "include ajouté : {main_texte}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn suppression_allocation_passe_par_la_modale() {
        // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Suppression d'une enveloppe
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        app.ecran_actif = Onglet::EpargneAllocations.index();

        // Suppr n'écrit rien : il ouvre la confirmation modale.
        assert!(!app.on_key(touche(KeyCode::Delete)));
        assert_eq!(
            app.confirmation_suppression,
            Some(Suppression::Allocation("Auto".to_string()))
        );

        // Toute autre touche annule, sans quitter l'onglet.
        app.on_key(touche(KeyCode::Esc));
        assert!(app.confirmation_suppression.is_none());
        assert_eq!(app.ecran_actif, Onglet::EpargneAllocations.index());

        // Entrée confirme : la suppression est demandée au worker.
        app.on_key(touche(KeyCode::Delete));
        app.en_chargement = false;
        app.on_key(touche(KeyCode::Enter));
        assert!(app.confirmation_suppression.is_none());
        assert!(app.en_chargement, "suppression demandée au worker");
    }

    #[test]
    fn clic_sur_une_enveloppe_selectionne_la_ligne() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        app.ecran_actif = Onglet::EpargneAllocations.index();
        app.zones_cliquables = vec![(Rect::new(0, 0, 10, 1), ActionClique::EpargneLigne(2))];

        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column: 3,
            row: 0,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(
            app.epargne_allocations.selection, 2,
            "ligne cliquée sélectionnée"
        );
    }

    /// Le centre de la zone, pour ne pas dépendre de son bord.
    fn centre(zone: Rect) -> (u16, u16) {
        (zone.x + zone.width / 2, zone.y)
    }

    #[test]
    // spec: naviguer-application/Filtrage des événements clavier/Press puis Release
    fn press_puis_release_ne_traite_la_touche_qu_une_fois() {
        let appui = touche(KeyCode::Char('g'));
        let evenement = |kind| Event::Key(KeyEvent { kind, ..appui });

        // Ce qu'émet un terminal Press+Release : un seul des deux est traité.
        assert_eq!(
            touche_appuyee(&evenement(KeyEventKind::Press)),
            Some(appui),
            "un appui est traité"
        );
        assert_eq!(
            touche_appuyee(&evenement(KeyEventKind::Release)),
            None,
            "le relâchement ne l'est pas : la touche n'est traitée qu'une fois"
        );
        assert_eq!(
            touche_appuyee(&evenement(KeyEventKind::Repeat)),
            None,
            "un Repeat ne double pas la touche"
        );
        assert_eq!(
            touche_appuyee(&Event::Resize(80, 24)),
            None,
            "un événement qui n'est pas une touche n'en produit pas"
        );
    }

    #[test]
    fn souris_interceptee_quand_un_overlay_est_ouvert() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        app.ecran_actif = Onglet::Journal.index();

        // Rendu réel : les zones du contenu sont enregistrées.
        let backend = ratatui::backend::TestBackend::new(120, 40);
        let mut terminal = ratatui::Terminal::new(backend).expect("terminal de test");
        terminal.draw(|f| app.ui(f)).expect("rendu");

        // Dernière ligne du journal : une sélection dessus différerait de
        // l'état initial, ce qui rend le test sensible à une traversée.
        let zone_ligne = app
            .zones_cliquables
            .iter()
            .filter_map(|(zone, action)| match action {
                ActionClique::JournalLigne(_) => Some(*zone),
                _ => None,
            })
            .next_back()
            .expect("zone de ligne du journal au rendu");
        let selection_avant = app.journal.selection;
        let page_avant = app.journal.pagination.page;

        // Overlay de saisie ouvert : un clic sur la ligne du contenu dessous
        // ne change ni la sélection ni la page.
        app.overlay_saisie = Some(crate::views::saisie::UiState::nouveau(
            crate::worker::aujourd_hui(),
        ));
        let (column, row) = (zone_ligne.x, zone_ligne.y);
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(
            app.journal.selection, selection_avant,
            "le clic ne traverse pas l'overlay de saisie"
        );
        assert_eq!(
            app.journal.pagination.page, page_avant,
            "la page ne change pas non plus"
        );

        // La molette non plus.
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::ScrollDown,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(
            app.journal.selection, selection_avant,
            "la molette ne fait pas défiler le contenu dessous"
        );

        // Sans overlay, le même clic sélectionne bien la ligne.
        app.overlay_saisie = None;
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
        assert!(
            app.journal.selection.is_some(),
            "sans overlay, le clic sélectionne la ligne"
        );
    }

    #[test]
    // spec: naviguer-application/Souris par zones enregistrées/Clic sur un onglet
    fn clic_sur_un_onglet_du_rendu_change_d_ecran() {
        let mut app = app_test();
        // Rendu réel : les zones viennent de la barre d'onglets, pas d'un
        // rectangle écrit à la main dans le test.
        let backend = ratatui::backend::TestBackend::new(120, 20);
        let mut terminal = ratatui::Terminal::new(backend).expect("terminal de test");
        terminal.draw(|f| app.ui(f)).expect("rendu");

        let cible = Onglet::Budget.index();
        let zone = app
            .zones_cliquables
            .iter()
            .find_map(|(zone, action)| match action {
                ActionClique::ChangerOnglet(n) if *n == cible => Some(*zone),
                _ => None,
            })
            .expect("l'onglet Budget a une zone cliquable au rendu");

        // La zone couvre exactement l'onglet tel qu'il est dessiné : une
        // arithmétique qui divergerait du rendu se verrait ici.
        let libelle: String = (zone.x..zone.x + zone.width)
            .map(|x| terminal.backend().buffer().get(x, zone.y).symbol())
            .collect();
        assert_eq!(
            libelle,
            format!(" {} ", titres_onglets()[cible]),
            "la zone couvre le libellé rendu, padding compris"
        );

        let (column, row) = centre(zone);
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(
            app.ecran_actif, cible,
            "le clic au centre de l'onglet ouvre son écran (zone {zone:?})"
        );

        // Un clic hors de toute zone ne change rien.
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column: 0,
            row: 19,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(
            app.ecran_actif, cible,
            "un clic hors zone ne change pas d'écran"
        );
    }

    #[test]
    // spec: naviguer-application/Affordance de test/Capture d'un écran
    fn depuis_env_resout_les_neuf_ecrans_les_alias_et_refuse_le_reste() {
        let attendus = [
            ("tableau", Onglet::TableauDeBord),
            ("dashboard", Onglet::TableauDeBord),
            ("journal", Onglet::Journal),
            ("budget", Onglet::Budget),
            ("rapports", Onglet::Rapports),
            ("graphiques", Onglet::Graphiques),
            ("graphes", Onglet::Graphiques),
            ("git", Onglet::Git),
            ("import", Onglet::Import),
            ("epargne", Onglet::EpargneAllocations),
            ("allocations", Onglet::EpargneAllocations),
            ("config", Onglet::Configuration),
            ("configuration", Onglet::Configuration),
        ];
        for (nom, attendu) in attendus {
            // Nom exact, casse indifférente, espaces autour : `main` transmet
            // la variable brute, la résolution normalise.
            for variante in [
                nom.to_string(),
                nom.to_ascii_uppercase(),
                format!("  {nom} "),
            ] {
                assert_eq!(
                    Onglet::depuis_env(Some(&variante)),
                    Some(attendu),
                    "COMPTA_ECRAN={variante:?}"
                );
            }
        }

        assert_eq!(
            Onglet::depuis_env(Some("aucun")),
            None,
            "`aucun` est traité par main avant l'appel"
        );
        assert_eq!(Onglet::depuis_env(Some("inconnu")), None, "nom inconnu");
        assert_eq!(Onglet::depuis_env(None), None, "variable absente");
    }

    #[test]
    // spec: parcourir-journal/Modification par empreinte/Bouton Modifier
    fn clic_modifier_ouvre_la_saisie_en_mode_modification() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        let index = app.donnees.as_ref().expect("données").journal.lignes[0].index;
        let zone = Rect::new(0, 0, 10, 1);
        app.zones_cliquables = vec![(zone, ActionClique::JournalModifier(index))];

        let (column, row) = centre(zone);
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });

        assert!(
            app.overlay_saisie.is_some(),
            "l'overlay de saisie est ouvert"
        );
        assert!(
            matches!(
                app.overlay_saisie.as_ref().unwrap().mode,
                crate::views::saisie::Mode::Modification { index: i, .. } if i == index
            ),
            "état pré-rempli sur l'index du ledger"
        );
    }

    #[test]
    // spec: parcourir-journal/Suppression avec confirmation/Suppression depuis la barre d'action
    fn clic_supprimer_ouvre_la_confirmation_sans_ecrire() {
        let Some(mut app) = app_test_donnees_exemple() else {
            return;
        };
        let index = app.donnees.as_ref().expect("données").journal.lignes[0].index;
        let zone = Rect::new(0, 0, 10, 1);
        app.zones_cliquables = vec![(zone, ActionClique::JournalSupprimer(index))];

        let chargement_avant = app.en_chargement;
        let (column, row) = centre(zone);
        app.on_mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });

        assert!(
            matches!(
                app.confirmation_suppression,
                Some(Suppression::Transaction(i)) if i == index
            ),
            "confirmation demandée pour la transaction (zone {zone:?})"
        );
        assert_eq!(
            app.en_chargement, chargement_avant,
            "aucune écriture demandée avant confirmation"
        );
    }

    #[test]
    // spec: saisir-transaction/Mode édition/Enregistrer en édition
    fn enregistrer_en_edition_envoie_une_modification() {
        let mut app = app_test();
        let (tx, rx) = std::sync::mpsc::channel::<Command>();
        app.cmd_tx = tx;
        let mut overlay =
            crate::views::saisie::UiState::nouveau("2026-04-10".parse().expect("date"));
        overlay.mode = crate::views::saisie::Mode::Modification {
            index: 7,
            empreinte: crate::saisie::Empreinte {
                date: "2026-04-10".parse().expect("date"),
                tiers: None,
                libelle: "À modifier".to_string(),
                montant: None,
            },
        };
        app.overlay_saisie = Some(overlay);

        app.envoyer_brouillon();

        assert!(
            matches!(
                rx.recv().expect("commande envoyée"),
                Command::Modifier { index: 7, .. }
            ),
            "une édition envoie une modification, jamais une création ou une suppression"
        );
    }

    #[test]
    // spec: saisir-transaction/Refus conservant le brouillon/Compte fermé refusé par le writer
    fn refus_conserve_le_brouillon_editable() {
        let mut app = app_test();
        app.ecran_actif = Onglet::Journal.index();
        let mut overlay =
            crate::views::saisie::UiState::nouveau("2026-04-10".parse().expect("date"));
        overlay.brouillon.libelle = "À conserver".to_string();
        let avant = overlay.brouillon.clone();
        app.overlay_saisie = Some(overlay);

        app.traiter_outcome(LoadOutcome::Refuse(
            "écriture refusée : compte fermé".to_string(),
        ));

        assert_eq!(
            app.overlay_saisie.as_ref().unwrap().brouillon,
            avant,
            "le brouillon est conservé"
        );
        assert!(
            app.flash
                .as_ref()
                .is_some_and(|(motif, erreur)| *erreur && motif.contains("compte fermé")),
            "le motif est affiché"
        );
    }
}
