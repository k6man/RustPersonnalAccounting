//! Écran Journal (TUI) : liste des transactions avec filtres et pagination.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph, Row, Table, TableState},
};

use crate::app::ActionClique;
use crate::filters::{JournalFilter, Pagination};
use crate::fmt::eur;
use crate::viewmodel::JournalData;

/// Action utilisateur retournée par l'écran journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionJournal {
    /// Aucune action.
    Aucun,
    /// Modifier la transaction d'index `index` **du ledger** (pas la position
    /// dans la liste filtrée).
    Modifier(usize),
    /// Supprimer la transaction d'index `index` **du ledger** (pas la
    /// position dans la liste filtrée : l'application résout par cet index).
    Supprimer(usize),
    /// Retour au tableau de bord (Esc).
    RetourDashboard,
}

/// État de l'écran journal (filtres, sélection, pagination…).
#[derive(Debug, Clone, Default)]
pub struct UiState {
    pub selection: Option<usize>,
    /// Filtres actifs.
    pub filtre: JournalFilter,
    /// Pagination (100 lignes par page).
    pub pagination: Pagination,
    /// État du widget Table (pour le rendu stateful).
    table_state: TableState,
    /// Champ de filtre en cours d'édition (None = pas en édition).
    pub champ_filtre_actif: Option<ChampFiltre>,
    /// Overlay de filtres affiché (`true`) ou fermé (`false`, défaut).
    pub filtres_overlay: bool,
}

/// Champ de filtre en cours d'édition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChampFiltre {
    Texte,
    Compte,
    Tag,
    DateMin,
    DateMax,
    MontantMin,
    MontantMax,
}

/// Tampon texte édité pour un champ de filtre (les quatre bornes sont du
/// texte brut, réanalysé au filtrage).
fn texte_champ(filtre: &mut JournalFilter, champ: ChampFiltre) -> &mut String {
    match champ {
        ChampFiltre::Texte => &mut filtre.texte,
        ChampFiltre::Compte => &mut filtre.compte,
        ChampFiltre::Tag => &mut filtre.tag,
        ChampFiltre::DateMin => &mut filtre.date_min,
        ChampFiltre::DateMax => &mut filtre.date_max,
        ChampFiltre::MontantMin => &mut filtre.montant_min,
        ChampFiltre::MontantMax => &mut filtre.montant_max,
    }
}

impl UiState {
    pub fn new() -> Self {
        Self {
            selection: None,
            filtre: JournalFilter::default(),
            pagination: Pagination {
                page: 0,
                par_page: 100,
            },
            table_state: TableState::new(),
            champ_filtre_actif: None,
            filtres_overlay: false,
        }
    }

    /// Index de la ligne sélectionnée (clampé au nombre de lignes).
    pub fn selection_index(&self, nb_lignes: usize) -> usize {
        self.selection.unwrap_or(0).min(nb_lignes.saturating_sub(1))
    }

    /// Définit la sélection.
    pub fn set_selection(&mut self, index: usize) {
        self.selection = Some(index);
        self.table_state.select(Some(index));
    }

    /// Déplace la sélection d'une ligne vers le haut (molette ou flèche).
    pub fn monter(&mut self, nb_lignes: usize) {
        let actuel = self.selection_index(nb_lignes);
        if actuel > 0 {
            self.set_selection(actuel - 1);
        }
    }

    /// Déplace la sélection d'une ligne vers le bas (molette ou flèche).
    pub fn descendre(&mut self, nb_lignes: usize) {
        let actuel = self.selection_index(nb_lignes);
        if actuel < nb_lignes.saturating_sub(1) {
            self.set_selection(actuel + 1);
        }
    }
}

/// Dessine le journal et enregistre les zones cliquables des lignes.
pub fn afficher(
    f: &mut Frame,
    area: Rect,
    donnees: &JournalData,
    etat: &mut UiState,
    zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) -> Option<ActionJournal> {
    // Appliquer les filtres.
    let lignes_filtrees: Vec<_> = donnees
        .lignes
        .iter()
        .filter(|l| etat.filtre.correspond(l))
        .collect();

    // Pagination.
    etat.pagination.borner(lignes_filtrees.len());
    let (debut, fin) = etat.pagination.tranche(lignes_filtrees.len());
    let lignes_page = &lignes_filtrees[debut..fin];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // info + hints clavier
            Constraint::Min(0),    // tableau
        ])
        .split(area);

    // Les filtres sont dans un overlay (touche `/`), pas dans la barre principale.

    // Indicateur de filtre actif.
    let filtre_actif = if etat.filtre.actif() {
        " [FILTRE ACTIF]"
    } else {
        ""
    };
    // Total filtré **et** total général.
    let total = donnees.lignes.len();
    let info_texte = if lignes_filtrees.len() == total {
        format!(
            " {total} transaction(s) — page {}/{}{filtre_actif}",
            etat.pagination.page + 1,
            etat.pagination.pages(lignes_filtrees.len()),
        )
    } else {
        format!(
            " {} / {total} transaction(s) — page {}/{}{filtre_actif}",
            lignes_filtrees.len(),
            etat.pagination.page + 1,
            etat.pagination.pages(lignes_filtrees.len()),
        )
    };

    // 2. Info + hints clavier sur deux lignes.
    let info_lignes = vec![
        Line::from(info_texte),
        Line::from(" Entrée: modif · Suppr: suppr · /: filtres · ?: aide")
            .style(Style::default().fg(Color::DarkGray)),
    ];
    let info = Paragraph::new(info_lignes);
    f.render_widget(info, chunks[0]);

    // 2. Tableau des transactions (page courante).
    let rows: Vec<Row> = lignes_page
        .iter()
        .map(|ligne| {
            let compte_str: String = ligne
                .lignes_posting
                .iter()
                .map(|p| p.compte.clone())
                .collect::<Vec<_>>()
                .join(", ");
            let tags_str: String = ligne.tags.to_vec().join(" ");
            let flag = if ligne.flag == '*' { "" } else { "!" };
            let montant = ligne
                .montant
                .map(|m| eur(m).to_string())
                .unwrap_or_else(|| "–".to_string());
            Row::new(vec![
                ligne.date.to_string(),
                flag.to_string(),
                ligne.tiers.clone().unwrap_or_default(),
                ligne.libelle.clone(),
                compte_str,
                montant,
                tags_str,
            ])
        })
        .collect();

    if rows.is_empty() {
        let vide = Paragraph::new("Aucune transaction (filtre trop restrictif ?).")
            .block(Block::default().borders(Borders::ALL).title(" Journal "));
        f.render_widget(vide, chunks[1]);
        return None;
    }

    let nb_lignes = rows.len();
    let selection_page = etat.selection_index(nb_lignes);
    let selected = selection_page;
    etat.table_state.select(Some(selected));

    let tableau = Table::new(
        rows,
        [
            Constraint::Length(10), // date
            Constraint::Length(4),  // flag
            Constraint::Length(15), // tiers
            Constraint::Length(30), // libellé
            Constraint::Length(25), // comptes
            Constraint::Length(12), // montant
            Constraint::Length(15), // tags
        ],
    )
    .header(
        Row::new(vec![
            "Date", "F", "Tiers", "Libellé", "Comptes", "Montant", "Tags",
        ])
        .style(Style::default().add_modifier(Modifier::BOLD))
        .bottom_margin(1),
    )
    .block(Block::default().borders(Borders::ALL).title(format!(
        " Journal — ligne {} / {} (page {}/{}) ",
        selected + 1,
        nb_lignes,
        etat.pagination.page + 1,
        etat.pagination.pages(lignes_filtrees.len())
    )))
    .highlight_symbol(">> ")
    .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
    .column_spacing(1);

    f.render_stateful_widget(tableau, chunks[1], &mut etat.table_state);

    // Enregistrer les zones cliquables des lignes du tableau. Le tableau peut
    // avoir défilé (sélection hors de la zone visible) : la première ligne
    // affichée est `offset`, et non la première de la page.
    let offset = etat.table_state.offset();
    // Hauteur utile : bordures (2) + en-tête (1) + marge sous l'en-tête (1).
    let hauteur_lignes = usize::from(chunks[1].height.saturating_sub(4));
    for (i, ligne) in lignes_page
        .iter()
        .enumerate()
        .skip(offset)
        .take(hauteur_lignes)
    {
        let ligne_y = chunks[1].top() + 3 + (i - offset) as u16;
        zones_cliquables.push((
            Rect::new(chunks[1].left(), ligne_y, chunks[1].width, 1),
            ActionClique::JournalLigne(ligne.index),
        ));
    }

    None
}

/// Gère un événement clavier pour le journal.
///
/// Retourne une `ActionJournal` si l'utilisateur a demandé une action
/// (modifier, supprimer), `None` sinon.
pub fn on_key(
    key: crossterm::event::KeyEvent,
    etat: &mut UiState,
    lignes_filtrees: &[&crate::viewmodel::LigneJournal],
) -> Option<ActionJournal> {
    let nb_lignes = lignes_filtrees.len();
    let (debut, fin) = etat.pagination.tranche(nb_lignes);
    let nb_lignes_page = fin - debut;

    // Si l'overlay de filtres est ouvert, initialiser l'édition du premier champ.
    if etat.filtres_overlay && etat.champ_filtre_actif.is_none() {
        etat.champ_filtre_actif = Some(ChampFiltre::Texte);
    }

    // Si un champ de filtre est en édition, on capture toutes les touches pour ce champ.
    if let Some(champ) = etat.champ_filtre_actif {
        return match key.code {
            crossterm::event::KeyCode::Esc => {
                etat.champ_filtre_actif = None;
                // Si l'overlay est ouvert, le fermer aussi.
                if etat.filtres_overlay {
                    etat.filtres_overlay = false;
                }
                None
            }
            crossterm::event::KeyCode::Tab => {
                // Tab passe au champ suivant.
                let champs = [
                    ChampFiltre::Texte,
                    ChampFiltre::Compte,
                    ChampFiltre::Tag,
                    ChampFiltre::DateMin,
                    ChampFiltre::DateMax,
                    ChampFiltre::MontantMin,
                    ChampFiltre::MontantMax,
                ];
                if let Some(pos) = champs.iter().position(|&c| c == champ) {
                    let next = champs[(pos + 1) % champs.len()];
                    etat.champ_filtre_actif = Some(next);
                }
                None
            }
            crossterm::event::KeyCode::BackTab => {
                // Shift+Tab passe au champ précédent.
                let champs = [
                    ChampFiltre::Texte,
                    ChampFiltre::Compte,
                    ChampFiltre::Tag,
                    ChampFiltre::DateMin,
                    ChampFiltre::DateMax,
                    ChampFiltre::MontantMin,
                    ChampFiltre::MontantMax,
                ];
                if let Some(pos) = champs.iter().position(|&c| c == champ) {
                    let prev = champs[(pos + champs.len() - 1) % champs.len()];
                    etat.champ_filtre_actif = Some(prev);
                }
                None
            }
            crossterm::event::KeyCode::Enter => {
                // Entrée valide et sort de l'édition.
                etat.champ_filtre_actif = None;
                // Reborner la pagination après changement de filtre.
                etat.pagination.borner(nb_lignes);
                None
            }
            crossterm::event::KeyCode::Char(c) => {
                // Le champ conserve le texte saisi ; les bornes ne sont
                // réanalysées qu'au filtrage, donc une valeur incomplète
                // n'efface plus la frappe.
                texte_champ(&mut etat.filtre, champ).push(c);
                None
            }
            crossterm::event::KeyCode::Backspace => {
                texte_champ(&mut etat.filtre, champ).pop();
                None
            }
            _ => None,
        };
    }

    // Pas de champ en édition : raccourcis globaux du journal.
    match key.code {
        crossterm::event::KeyCode::Char('/') => {
            // '/' ouvre/ferme l'overlay de filtres.
            etat.filtres_overlay = !etat.filtres_overlay;
            etat.champ_filtre_actif = None;
            None
        }
        crossterm::event::KeyCode::Char('c')
            if key
                .modifiers
                .contains(crossterm::event::KeyModifiers::CONTROL) =>
        {
            // Ctrl+C est géré plus haut dans App::on_key.
            None
        }
        crossterm::event::KeyCode::Char('r') => {
            // 'r' réinitialise les filtres.
            etat.filtre = JournalFilter::default();
            etat.pagination.page = 0;
            etat.pagination.borner(nb_lignes);
            None
        }
        crossterm::event::KeyCode::Esc => {
            // Esc ferme l'overlay de filtres s'il est ouvert, sinon retourne
            // au tableau de bord.
            if etat.filtres_overlay {
                etat.filtres_overlay = false;
                None
            } else {
                Some(ActionJournal::RetourDashboard)
            }
        }
        crossterm::event::KeyCode::PageUp => {
            if etat.pagination.page > 0 {
                etat.pagination.page -= 1;
                // Sélection locale à la page : la première ligne de la
                // nouvelle page, et non un index global d'avant déplacement.
                etat.set_selection(0);
            }
            None
        }
        crossterm::event::KeyCode::PageDown => {
            let total_pages = etat.pagination.pages(nb_lignes);
            if etat.pagination.page + 1 < total_pages {
                etat.pagination.page += 1;
                etat.set_selection(0);
            }
            None
        }
        crossterm::event::KeyCode::Up => {
            etat.monter(nb_lignes_page);
            None
        }
        crossterm::event::KeyCode::Down => {
            etat.descendre(nb_lignes_page);
            None
        }
        crossterm::event::KeyCode::Enter => {
            let actuel = etat.selection_index(nb_lignes_page);
            // Index du ledger, comme Supprimer : un filtre actif décale la
            // position dans la liste filtrée.
            lignes_filtrees
                .get(debut + actuel)
                .map(|ligne| ActionJournal::Modifier(ligne.index))
        }
        crossterm::event::KeyCode::Delete | crossterm::event::KeyCode::Backspace => {
            let actuel = etat.selection_index(nb_lignes_page);
            if actuel < nb_lignes_page {
                // Index du ledger, pas la position dans la liste filtrée :
                // c'est lui que l'application supprime et affiche dans la
                // modale (un filtre actif décale les deux).
                lignes_filtrees
                    .get(debut + actuel)
                    .map(|ligne| ActionJournal::Supprimer(ligne.index))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Liste des raccourcis clavier de l'onglet Journal.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    use crate::views::aide::{Categorie, Raccourci};
    vec![
        Raccourci::new("↑ / ↓", "Déplacer la sélection", Categorie::Navigation),
        Raccourci::new("PageUp/Down", "Changer de page", Categorie::Navigation),
        Raccourci::new("Molette", "Déplacer la sélection", Categorie::Navigation),
        Raccourci::new("Entrée", "Modifier la transaction", Categorie::Actions),
        Raccourci::new("Suppr", "Supprimer (avec confirmation)", Categorie::Actions),
        Raccourci::new("n", "Nouvelle transaction (overlay)", Categorie::Actions),
        Raccourci::new("/", "Déployer/replier les filtres", Categorie::Filtres),
        Raccourci::new("r", "Réinitialiser les filtres", Categorie::Filtres),
    ]
}

/// Dessine l'overlay de filtres (popup centré avec bordure).
pub fn afficher_overlay_filtres(
    f: &mut Frame,
    area: Rect,
    etat: &mut UiState,
    zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) {
    if !etat.filtres_overlay {
        return;
    }

    // Zone centrée pour l'overlay.
    let largeur = 80.min(area.width.saturating_sub(4));
    let hauteur = 10.min(area.height.saturating_sub(4));
    let zone = Rect {
        x: area.x + (area.width.saturating_sub(largeur)) / 2,
        y: area.y + (area.height.saturating_sub(hauteur)) / 2,
        width: largeur,
        height: hauteur,
    };

    f.render_widget(ratatui::widgets::Clear, zone);

    // Bordure autour de l'overlay.
    let bloc = Block::default()
        .borders(Borders::ALL)
        .title(" Filtres ")
        .style(Style::default().fg(Color::White).bg(Color::DarkGray));
    let zone_interne = bloc.inner(zone);
    f.render_widget(bloc, zone);

    // Champs de filtres dans la zone interne.
    let filtre_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Texte
            Constraint::Length(1), // Compte
            Constraint::Length(1), // Tag
            Constraint::Length(1), // Date min → max
            Constraint::Length(1), // Montant min → max
            Constraint::Length(1), // hint
        ])
        .split(zone_interne);

    let filtres = [
        ("Texte", etat.filtre.texte.clone(), ChampFiltre::Texte),
        ("Compte", etat.filtre.compte.clone(), ChampFiltre::Compte),
        ("Tag", etat.filtre.tag.clone(), ChampFiltre::Tag),
        (
            "Date",
            format!("{} → {}", etat.filtre.date_min, etat.filtre.date_max),
            ChampFiltre::DateMin,
        ),
        (
            "Montant",
            format!("{} → {}", etat.filtre.montant_min, etat.filtre.montant_max),
            ChampFiltre::MontantMin,
        ),
    ];

    for (i, (label, value, champ)) in filtres.iter().enumerate() {
        let is_active = etat.champ_filtre_actif == Some(*champ);
        let style = if is_active {
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        let texte = format!(" {}: {}", label, value);
        let para = Paragraph::new(texte).style(style);
        f.render_widget(para, filtre_chunks[i]);

        zones_cliquables.push((filtre_chunks[i], ActionClique::JournalFiltre(*champ)));
    }

    // Hint en bas.
    let hint =
        Paragraph::new(" Esc: fermer · /: basculer").style(Style::default().fg(Color::DarkGray));
    f.render_widget(hint, filtre_chunks[5]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raccourcis_journal() {
        let raccourcis = raccourcis();
        assert!(!raccourcis.is_empty());
        // Vérifier que les raccourcis essentiels sont présents.
        assert!(raccourcis.iter().any(|r| r.touche == "Entrée"));
        assert!(raccourcis.iter().any(|r| r.touche == "Suppr"));
        assert!(raccourcis.iter().any(|r| r.touche == "n"));
        assert!(raccourcis.iter().any(|r| r.touche == "/"));
    }
}
