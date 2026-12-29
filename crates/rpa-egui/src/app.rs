//! Application GUI egui : état, boucle de rendu, gestion des événements.
//!
//! Intègre le worker (chargement/écriture du ledger), le watcher notify
//! (rechargement auto) et le lock fichier (écritures sérialisées entre
//! processus).

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use egui::Ui;

use rpa_app::worker::{self, Command, LoadOutcome};
use rpa_app::viewmodel::{DashboardData, UiData};
use rpa_core::resoudre_ledger;

/// Onglets de l'application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Onglet {
    TableauDeBord,
    Journal,
    Saisie,
    Budget,
    Rapports,
    Graphiques,
    Git,
    Import,
    EpargneAllocations,
}

impl Onglet {
    pub const TOUS: [Onglet; 9] = [
        Onglet::TableauDeBord,
        Onglet::Journal,
        Onglet::Saisie,
        Onglet::Budget,
        Onglet::Rapports,
        Onglet::Graphiques,
        Onglet::Git,
        Onglet::Import,
        Onglet::EpargneAllocations,
    ];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::TableauDeBord => "Tableau de bord",
            Self::Journal => "Journal",
            Self::Saisie => "Saisie",
            Self::Budget => "Budget",
            Self::Rapports => "Rapports",
            Self::Graphiques => "Graphiques",
            Self::Git => "Git",
            Self::Import => "Import",
            Self::EpargneAllocations => "Épargne / Allocations",
        }
    }

    pub fn nom_env(self) -> &'static str {
        match self {
            Self::TableauDeBord => "dashboard",
            Self::Journal => "journal",
            Self::Saisie => "saisie",
            Self::Budget => "budget",
            Self::Rapports => "rapports",
            Self::Graphiques => "graphiques",
            Self::Git => "git",
            Self::Import => "import",
            Self::EpargneAllocations => "epargne",
        }
    }
}

/// Application egui principale.
pub struct App {
    onglet_actif: Onglet,
    /// Récepteur des outcomes du worker.
    outcome_rx: Receiver<LoadOutcome>,
    /// Envoyé des commandes au worker.
    #[allow(dead_code)]
    cmd_tx: std::sync::mpsc::Sender<Command>,
    /// Watcher notify (doit rester en vie).
    _watcher: notify::RecommendedWatcher,
    /// Lock fichier pour les écritures.
    _lock_file: Option<std::fs::File>,
    /// Chemin du ledger résolu.
    ledger_path: PathBuf,
    /// Message d'erreur ou de statut.
    flash: Option<String>,
    /// Données du dashboard (chargées par le worker).
    dashboard_data: Option<DashboardData>,
    /// Données du journal (chargées par le worker).
    journal_data: Option<rpa_app::viewmodel::JournalData>,
    /// Données UI globales.
    ui_data: Option<std::sync::Arc<UiData>>,
}

impl App {
    /// Crée une nouvelle instance de l'application.
    pub fn new(ledger_path: PathBuf) -> Self {
        let (cmd_tx, outcome_rx) = worker::demarrer(ledger_path.clone());
        let watcher = worker::demarrer_watcher(&ledger_path, cmd_tx.clone());

        // Ouvre le lock fichier sur le répertoire du ledger
        let lock_file = ledger_path.parent().and_then(|dir| {
            let lock_path = dir.join(".rpa.lock");
            std::fs::File::create(lock_path).ok()
        });

        Self {
            onglet_actif: Onglet::TableauDeBord,
            outcome_rx,
            cmd_tx,
            _watcher: watcher,
            _lock_file: lock_file,
            ledger_path,
            flash: None,
            dashboard_data: None,
            journal_data: None,
            ui_data: None,
        }
    }

    /// Traite les outcomes en attente du worker.
    fn traiter_outcomes(&mut self) {
        while let Ok(outcome) = self.outcome_rx.try_recv() {
            match outcome {
                LoadOutcome::Pret(donnees) => {
                    self.dashboard_data = Some(donnees.tableau_de_bord.clone());
                    self.journal_data = Some(donnees.journal.clone());
                    self.ui_data = Some(donnees);
                    self.flash = Some("Ledger chargé".to_string());
                }
                LoadOutcome::Echec(e) => {
                    self.flash = Some(format!("Erreur : {}", e));
                }
                LoadOutcome::Ecrit { message, .. } => {
                    self.flash = Some(message);
                }
                _ => {}
            }
        }
    }

    fn render_barre_onglets(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for onglet in Onglet::TOUS {
                let selected = onglet == self.onglet_actif;
                let response = ui.selectable_label(selected, onglet.libelle());
                if response.clicked() {
                    self.onglet_actif = onglet;
                }
                // Clic droit : menu contextuel pour détacher
                response.context_menu(|ui| {
                    if ui.button("Ouvrir dans une nouvelle fenêtre").clicked() {
                        lancer_processus_dedie(onglet);
                        ui.close();
                    }
                });
            }
        });
    }

    fn render_ecran(&mut self, ui: &mut Ui) {
        let ui_data_ref = self.ui_data.as_deref();
        match self.onglet_actif {
            Onglet::TableauDeBord => {
                crate::views::dashboard::render(ui, self.dashboard_data.as_ref())
            }
            Onglet::Journal => {
                crate::views::journal::render(ui, self.journal_data.as_ref())
            }
            Onglet::Saisie => crate::views::saisie::render(ui, ui_data_ref),
            Onglet::Budget => crate::views::budget::render(ui, ui_data_ref),
            Onglet::Rapports => crate::views::rapports::render(ui, ui_data_ref),
            Onglet::Graphiques => crate::views::graphiques::render(ui, ui_data_ref),
            Onglet::Git => crate::views::git::render(ui),
            Onglet::Import => crate::views::import::render(ui),
            Onglet::EpargneAllocations => {
                crate::views::epargne_allocations::render(ui, ui_data_ref)
            }
        }

        if let Some(ref msg) = self.flash {
            ui.separator();
            ui.colored_label(egui::Color32::YELLOW, msg);
        }
        ui.label(format!("Ledger : {}", self.ledger_path.display()));
    }
}

impl Default for App {
    fn default() -> Self {
        // Résout le chemin du ledger
        let resolution = resoudre_ledger(None, None, None);
        let ledger_path = resolution.chemin;

        let onglet_actif = std::env::var("COMPTA_ECRAN")
            .ok()
            .and_then(|s| {
                Onglet::TOUS
                    .iter()
                    .find(|o| o.nom_env() == s)
                    .copied()
            })
            .unwrap_or(Onglet::TableauDeBord);

        let mut app = Self::new(ledger_path);
        app.onglet_actif = onglet_actif;
        app
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // Traite les outcomes du worker
        self.traiter_outcomes();

        self.render_barre_onglets(ui);
        ui.separator();
        self.render_ecran(ui);

        // Demande un repaint pour traiter les outcomes du worker
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
}

/// Lance un nouveau processus rpa-egui dédié à l'onglet donné.
fn lancer_processus_dedie(onglet: Onglet) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe)
            .env("COMPTA_ECRAN", onglet.nom_env())
            .spawn();
    }
}
