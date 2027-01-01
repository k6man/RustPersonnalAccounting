//! Écran Git (TUI).
//!
//! Affiche le statut des fichiers modifiés, le résumé du diff, l'historique
//! des commits filtré sur le ledger, et permet de commiter avec un message
//! prérempli (suggéré automatiquement). La validation du ledger est faite
//! côté app avant le commit (ADR-002 : git2 n'exécute pas les hooks).

use crossterm::event::KeyEvent;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph, Row, Table},
};

use rpa_git::EtatFichier;

use crate::app::ActionClique;
use crate::widgets::text_input::TextInput;
use crate::worker::GitDonnees;

/// Action utilisateur retournée par l'écran git.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionGit {
    /// Aucune action.
    Aucun,
    /// Actualiser le statut.
    Actualiser,
    /// Commiter avec le message donné.
    Commit(String),
}

/// État de l'écran git (message de commit en cours d'édition, champ actif).
#[derive(Debug, Clone, Default)]
pub struct UiState {
    /// Message de commit en cours d'édition.
    pub message: TextInput,
    /// Champ actuellement sélectionné (message ou bouton commit).
    pub champ_actif: ChampGit,
    /// Ligne sélectionnée dans le tableau des fichiers.
    pub selection: usize,
    /// Première ligne visible du tableau des fichiers.
    pub defilement: usize,
}

/// Champ actuellement sélectionné dans l'écran Git.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChampGit {
    #[default]
    Message,
    Commit,
}

impl ChampGit {
    pub fn suivant(self) -> Self {
        match self {
            Self::Message => Self::Commit,
            Self::Commit => Self::Message,
        }
    }

    pub fn precedent(self) -> Self {
        self.suivant()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Message => "Message de commit",
            Self::Commit => "Commiter",
        }
    }
}

impl UiState {
    pub fn nouveau() -> Self {
        Self {
            message: TextInput::new().label("Message de commit").max_width(80),
            champ_actif: ChampGit::Message,
            selection: 0,
            defilement: 0,
        }
    }

    /// Borne la sélection et le défilement à `nb` fichiers (après un
    /// rechargement, une suppression ou un renommage).
    pub fn borner_selection(&mut self, nb: usize) {
        if nb == 0 {
            self.selection = 0;
            self.defilement = 0;
        } else if self.selection >= nb {
            self.selection = nb - 1;
        }
        if self.defilement > self.selection {
            self.defilement = self.selection;
        }
    }

    /// Définit le message suggéré dans le champ d'édition.
    pub fn set_message_suggere(&mut self, suggestion: &str) {
        self.message = TextInput::with_value(suggestion.to_string())
            .label("Message de commit")
            .max_width(80);
        self.message.cursor = self.message.value.len();
    }
}

/// Dessine l'écran git dans la zone `area`.
/// Les actions utilisateur sont gérées par `on_key` et les zones cliquables ;
/// le rendu ne retourne rien.
pub fn afficher(
    f: &mut Frame,
    area: Rect,
    git: &GitDonnees,
    etat: &mut UiState,
    zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4), // résumé du diff
            Constraint::Length(8), // statut des fichiers
            Constraint::Length(6), // message de commit
            Constraint::Length(3), // bouton commit
            Constraint::Min(0),    // historique
        ])
        .split(area);

    // 1. Résumé du diff (+ conflits de fusion, qui bloquent le commit).
    let resume = &git.resume;
    let conflits: Vec<&str> = git
        .fichiers
        .iter()
        .filter(|f| f.etats.contains(&EtatFichier::Conflit))
        .map(|f| f.chemin.as_str())
        .collect();
    let mut resume_ligne = format!(
        " Fichiers : {} | Insertions : {} | Suppressions : {}",
        resume.fichiers, resume.insertions, resume.suppressions
    );
    if !conflits.is_empty() {
        resume_ligne.push_str(&format!("\n Conflit non résolu : {}", conflits.join(", ")));
    }
    let resume_texte = Paragraph::new(resume_ligne)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Diff HEAD → Index "),
        )
        .style(Style::default().fg(Color::White));
    f.render_widget(resume_texte, chunks[0]);

    // 2. Statut des fichiers (index + arborescence), y compris renommages.
    etat.borner_selection(git.fichiers.len());
    let visibles = chunks[1].height.saturating_sub(3).max(1) as usize;
    if etat.selection < etat.defilement {
        etat.defilement = etat.selection;
    } else if etat.selection >= etat.defilement + visibles {
        etat.defilement = etat.selection + 1 - visibles;
    }
    if git.fichiers.is_empty() {
        let vide = Paragraph::new("Aucun fichier modifié.")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Statut des fichiers "),
            )
            .style(Style::default().fg(Color::Gray));
        f.render_widget(vide, chunks[1]);
    } else {
        let rows: Vec<Row> = git
            .fichiers
            .iter()
            .skip(etat.defilement)
            .take(visibles)
            .enumerate()
            .map(|(rang, fichier)| {
                let libelle = fichier
                    .etats
                    .iter()
                    .map(|e| e.libelle())
                    .collect::<Vec<_>>()
                    .join(", ");
                let chemin = match &fichier.origine {
                    Some(origine) => format!("{origine} → {}", fichier.chemin),
                    None => fichier.chemin.clone(),
                };
                let style = if fichier.etats.contains(&EtatFichier::Conflit) {
                    Style::default().fg(Color::Red)
                } else if etat.defilement + rang == etat.selection {
                    Style::default().bg(Color::Blue).fg(Color::White)
                } else {
                    Style::default()
                };
                Row::new(vec![libelle, chemin]).style(style)
            })
            .collect();
        let tableau = Table::new(rows, [Constraint::Length(20), Constraint::Min(20)])
            .header(
                Row::new(vec!["État", "Fichier"])
                    .style(Style::default().add_modifier(Modifier::BOLD)),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" Statut des fichiers ({}) ", git.fichiers.len())),
            )
            .column_spacing(1);
        f.render_widget(tableau, chunks[1]);
    }

    // 3. Zone de saisie du message de commit (focus + caret synchronisés au
    // rendu : `champ_actif` reste la seule source de vérité).
    etat.message
        .set_focused(etat.champ_actif == ChampGit::Message);
    let style_message = if etat.champ_actif == ChampGit::Message {
        Style::default().bg(Color::Blue).fg(Color::White)
    } else {
        Style::default()
    };
    let message_block = Block::default()
        .borders(Borders::ALL)
        .title(" Message de commit ");
    let message_paragraph = Paragraph::new(etat.message.ligne_avec_curseur())
        .block(message_block)
        .style(style_message);
    f.render_widget(message_paragraph, chunks[2]);

    // 4. Bouton commit — refusé tant qu'un conflit n'est pas résolu.
    let commit_disponible = resume.fichiers > 0 && conflits.is_empty();
    let message_saisi = !etat.message.value.trim().is_empty();
    let commit_style = if etat.champ_actif == ChampGit::Commit && commit_disponible {
        Style::default()
            .bg(Color::Green)
            .fg(Color::Black)
            .add_modifier(Modifier::BOLD)
    } else if !commit_disponible {
        Style::default().fg(Color::DarkGray)
    } else {
        Style::default()
    };
    let bouton_commit = Paragraph::new(format!(
        " [ {} ] ",
        if !conflits.is_empty() {
            "Conflit non résolu"
        } else if resume.fichiers > 0 {
            "Commiter"
        } else {
            "Rien à commiter"
        }
    ))
    .block(Block::default().borders(Borders::ALL).title(" Action "))
    .style(commit_style);
    f.render_widget(bouton_commit, chunks[3]);

    // Zone cliquable du bouton : l'action capture le message affiché (les
    // zones sont reconstruites à chaque frame, donc toujours à jour).
    if commit_disponible && message_saisi {
        let zone = Rect::new(
            chunks[3].left() + 1,
            chunks[3].top() + 1,
            chunks[3].width.saturating_sub(2),
            1,
        );
        zones_cliquables.push((
            zone,
            ActionClique::GitCommit(etat.message.value.trim().to_string()),
        ));
    }

    // 4. Historique des commits (filtré sur le ledger) — lecture seule.
    if git.disponible && !git.historique.is_empty() {
        let rows: Vec<Row> = git
            .historique
            .iter()
            .take(15)
            .map(|c| {
                Row::new(vec![
                    c.oid.clone(),
                    c.date.clone(),
                    c.auteur.clone(),
                    c.sujet.clone(),
                ])
            })
            .collect();
        let tableau = Table::new(
            rows,
            [
                Constraint::Length(10),
                Constraint::Length(16),
                Constraint::Length(20),
                Constraint::Length(30),
            ],
        )
        .header(
            Row::new(vec!["OID", "Date", "Auteur", "Sujet"])
                .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Historique (15 derniers) "),
        )
        .column_spacing(1);
        f.render_widget(tableau, chunks[4]);
    } else if git.disponible {
        let vide = Paragraph::new("Aucun commit dans l'historique du ledger.")
            .block(Block::default().borders(Borders::ALL).title(" Historique "))
            .style(Style::default().fg(Color::Gray));
        f.render_widget(vide, chunks[4]);
    }
}

/// Gère un événement clavier pour le Git.
pub fn on_key(key: KeyEvent, etat: &mut UiState, nb_fichiers: usize) -> Option<ActionGit> {
    use crossterm::event::KeyCode;

    // Délégation au TextInput si le champ message est actif : la touche
    // consommée devient Aucun (et non None) pour signaler à l'app que la
    // frappe est du texte — pas une commande globale (q, r…).
    if etat.champ_actif == ChampGit::Message && etat.message.on_key(key) {
        return Some(ActionGit::Aucun);
    }

    etat.borner_selection(nb_fichiers);
    match key.code {
        KeyCode::Up => {
            etat.selection = etat.selection.saturating_sub(1);
            Some(ActionGit::Aucun)
        }
        KeyCode::Down => {
            if nb_fichiers > 0 {
                etat.selection = (etat.selection + 1).min(nb_fichiers - 1);
            }
            Some(ActionGit::Aucun)
        }
        KeyCode::PageUp => {
            etat.selection = etat.selection.saturating_sub(5);
            Some(ActionGit::Aucun)
        }
        KeyCode::PageDown => {
            if nb_fichiers > 0 {
                etat.selection = (etat.selection + 5).min(nb_fichiers - 1);
            }
            Some(ActionGit::Aucun)
        }
        KeyCode::Tab => {
            etat.champ_actif = etat.champ_actif.suivant();
            Some(ActionGit::Aucun)
        }
        KeyCode::Char('t') => {
            etat.champ_actif = etat.champ_actif.precedent();
            Some(ActionGit::Aucun)
        }
        KeyCode::Enter => match etat.champ_actif {
            ChampGit::Commit => {
                let message = etat.message.value.trim().to_string();
                if !message.is_empty() {
                    Some(ActionGit::Commit(message))
                } else {
                    Some(ActionGit::Aucun)
                }
            }
            ChampGit::Message => {
                etat.champ_actif = ChampGit::Commit;
                Some(ActionGit::Aucun)
            }
        },
        KeyCode::Char('r') => Some(ActionGit::Actualiser),
        _ => None,
    }
}

/// Liste des raccourcis clavier de l'onglet Git.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    use crate::views::aide::{Categorie, Raccourci};
    vec![
        Raccourci::new("↑ / ↓", "Déplacer la sélection", Categorie::Navigation),
        Raccourci::new(
            "Tab / t",
            "Champ suivant / précédent",
            Categorie::Navigation,
        ),
        Raccourci::new("Entrée", "Commit (bouton sélectionné)", Categorie::Actions),
        Raccourci::new("r", "Rafraîchir le statut", Categorie::Actions),
    ]
}
