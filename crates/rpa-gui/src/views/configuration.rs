//! Onglet Configuration (TUI) : édition des préférences applicatives.
//!
//! Permet de modifier le fichier `~/.config/RustPersonnalAccounting/config.toml`
//! via une interface formulaire : chemin du ledger, compte d'équilibrage par
//! défaut, profil d'import par défaut, et rollover par famille.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::ActionClique;
use crate::config::Config;
use crate::viewmodel::InfoCompte;
use crate::widgets::text_input::TextInput;

/// Champ actuellement sélectionné dans le formulaire de configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Champ {
    #[default]
    CheminLedger,
    CompteEquilibrage,
    ProfilImport,
    Rollover,
}

impl Champ {
    pub const COUNT: usize = 4;

    pub fn label(self) -> &'static str {
        match self {
            Self::CheminLedger => "Chemin du ledger",
            Self::CompteEquilibrage => "Compte équilibrage",
            Self::ProfilImport => "Profil d'import",
            Self::Rollover => "Rollover",
        }
    }

    pub fn suivant(self) -> Self {
        match self {
            Self::CheminLedger => Self::CompteEquilibrage,
            Self::CompteEquilibrage => Self::ProfilImport,
            Self::ProfilImport => Self::Rollover,
            Self::Rollover => Self::CheminLedger,
        }
    }

    pub fn precedent(self) -> Self {
        match self {
            Self::CheminLedger => Self::Rollover,
            Self::CompteEquilibrage => Self::CheminLedger,
            Self::ProfilImport => Self::CompteEquilibrage,
            Self::Rollover => Self::ProfilImport,
        }
    }
}

/// État de l'onglet Configuration.
#[derive(Debug, Clone)]
pub struct UiState {
    /// Champ actuellement sélectionné.
    pub champ_actif: Champ,
    /// TextInput pour le chemin du ledger.
    pub input_chemin: TextInput,
    /// TextInput pour le compte d'équilibrage.
    pub input_compte: TextInput,
    /// TextInput pour le profil d'import.
    pub input_profil: TextInput,
    /// Message d'erreur ou de succès après sauvegarde.
    pub message: Option<(String, bool)>,
    /// Index de la famille de rollover sélectionnée.
    pub rollover_selection: usize,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            champ_actif: Champ::default(),
            input_chemin: TextInput::default(),
            input_compte: TextInput::default(),
            input_profil: TextInput::default(),
            message: None,
            rollover_selection: 0,
        }
    }
}

impl UiState {
    /// Initialise l'état depuis la configuration chargée.
    pub fn depuis_config(config: &Config) -> Self {
        let mut etat = Self::default();
        etat.input_chemin = TextInput::with_value(
            config
                .chemin_ledger
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
        );
        etat.input_compte = TextInput::with_value(
            config
                .compte_equilibrage_defaut
                .clone()
                .unwrap_or_default(),
        );
        etat.input_profil = TextInput::with_value(
            config
                .profil_import_defaut
                .clone()
                .unwrap_or_default(),
        );
        etat
    }

    /// Applique les valeurs des champs à la configuration.
    pub fn appliquer_vers_config(&self, config: &mut Config) {
        let chemin = self.input_chemin.value.trim();
        config.chemin_ledger = if chemin.is_empty() {
            None
        } else {
            Some(std::path::PathBuf::from(chemin))
        };

        let compte = self.input_compte.value.trim();
        config.compte_equilibrage_defaut = if compte.is_empty() {
            None
        } else {
            Some(compte.to_string())
        };

        let profil = self.input_profil.value.trim();
        config.profil_import_defaut = if profil.is_empty() {
            None
        } else {
            Some(profil.to_string())
        };
    }

    /// Gère un événement clavier. Retourne `true` si la touche a été consommée.
    pub fn on_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Tab => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    self.champ_actif = self.champ_actif.precedent();
                } else {
                    self.champ_actif = self.champ_actif.suivant();
                }
                true
            }
            KeyCode::BackTab => {
                self.champ_actif = self.champ_actif.precedent();
                true
            }
            KeyCode::Up => {
                self.champ_actif = self.champ_actif.precedent();
                true
            }
            KeyCode::Down => {
                self.champ_actif = self.champ_actif.suivant();
                true
            }
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                // Ctrl+S : sauvegarde (gérée par app.rs)
                false
            }
            _ => {
                // Dans un champ texte, les caractères sont insérés.
                let input = match self.champ_actif {
                    Champ::CheminLedger => Some(&mut self.input_chemin),
                    Champ::CompteEquilibrage => Some(&mut self.input_compte),
                    Champ::ProfilImport => Some(&mut self.input_profil),
                    Champ::Rollover => None,
                };
                if let Some(input) = input {
                    input.on_key(key)
                } else {
                    false
                }
            }
        }
    }
}

/// Dessine l'onglet Configuration.
pub fn afficher(
    f: &mut Frame,
    area: Rect,
    etat: &mut UiState,
    config: &Config,
    _comptes: &[InfoCompte],
    _zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8), // formulaire
            Constraint::Min(0),    // rollover
            Constraint::Length(3), // message / aide
        ])
        .split(area);

    // 1. Formulaire des champs texte.
    let formulaire = vec![
        ligne_champ(
            "Chemin du ledger",
            &etat.input_chemin,
            etat.champ_actif == Champ::CheminLedger,
        ),
        ligne_champ(
            "Compte équilibrage",
            &etat.input_compte,
            etat.champ_actif == Champ::CompteEquilibrage,
        ),
        ligne_champ(
            "Profil d'import",
            &etat.input_profil,
            etat.champ_actif == Champ::ProfilImport,
        ),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Tab: champ suivant · ", Style::default().fg(Color::DarkGray)),
            Span::styled("Ctrl+S: sauvegarder", Style::default().fg(Color::Cyan)),
        ]),
    ];
    let bloc = Block::default()
        .borders(Borders::ALL)
        .title(" Préférences ");
    f.render_widget(Paragraph::new(formulaire).block(bloc), chunks[0]);

    // 2. Rollover par famille.
    let rollover_lignes = vec![
        Line::from(" Rollover par famille ").style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Line::from(""),
    ];
    let mut rollover_lignes = rollover_lignes;
    for (famille, actif) in &config.rollover {
        let coche = if *actif { "[x]" } else { "[ ]" };
        rollover_lignes.push(Line::from(format!("  {} {}", coche, famille)));
    }
    if config.rollover.is_empty() {
        rollover_lignes.push(Line::from("  (aucune famille configurée)").style(
            Style::default().fg(Color::DarkGray),
        ));
    }
    let bloc_rollover = Block::default()
        .borders(Borders::ALL)
        .title(" Rollover ");
    f.render_widget(
        Paragraph::new(rollover_lignes).block(bloc_rollover),
        chunks[1],
    );

    // 3. Message ou aide.
    let message_texte = if let Some((msg, est_erreur)) = &etat.message {
        let style = if *est_erreur {
            Style::default().fg(Color::White).bg(Color::Red)
        } else {
            Style::default().fg(Color::White).bg(Color::Green)
        };
        Paragraph::new(format!(" {msg} ")).style(style)
    } else {
        Paragraph::new(" Ctrl+S: sauvegarder · Esc: retour au tableau de bord")
            .style(Style::default().fg(Color::DarkGray))
    };
    f.render_widget(message_texte, chunks[2]);
}

/// Ligne « Étiquette : valeur » avec focus visuel.
fn ligne_champ(etiquette: &str, input: &TextInput, actif: bool) -> Line<'static> {
    let style_etiquette = if actif {
        Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let mut spans = vec![Span::styled(
        format!(" {:<20} ", format!("{etiquette} :")),
        style_etiquette,
    )];
    for mut span in input.ligne_avec_curseur().spans {
        if actif && span.style.bg.is_none() {
            span.style = span.style.bg(Color::Blue);
        }
        spans.push(span);
    }
    Line::from(spans)
}
