//! Vue « Épargne / Allocations » : visualisation et édition des enveloppes d'allocation
//! sur l'épargne non bloquée (Livret A, LDD, etc.).

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::app::ActionClique;
use crate::widgets::text_input::TextInput;
use rpa_core::AllocationsView;
use rust_decimal::Decimal;

/// Action utilisateur retournée par l'écran Épargne / Allocations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Aucune action.
    Aucun,
    /// Demander le chargement des allocations.
    Charger,
    /// Écrire/mettre à jour une allocation.
    EcrireAllocation(String, Decimal),
    /// Supprimer une allocation.
    SupprimerAllocation(String),
    /// Retour au tableau de bord.
    RetourDashboard,
}

/// État UI pour l'onglet Épargne / Allocations.
#[derive(Debug, Default)]
pub struct UiState {
    /// Index de l'enveloppe sélectionnée dans la liste.
    pub selection: usize,
    /// État de la liste (scroll, sélection).
    pub list_state: ListState,
    /// Mode édition inline : `Some((nom_enveloppe, index))` si en cours d'édition.
    /// index == usize::MAX signifie nouvelle enveloppe (nom vide).
    pub edition: Option<(String, usize)>,
    /// Pour nouvelle enveloppe : true = saisie du nom, false = saisie du montant.
    pub edition_nom_phase: bool,
    /// Buffer de saisie pour le montant en cours d'édition.
    pub edition_buffer: String,
    /// La valeur du champ est préremplie : la première frappe la remplace
    /// au lieu de s'y coller (« 1200 » + « 3000 » ne doit pas donner « 12003000 »).
    pub remplacer_au_premier_char: bool,
    /// Zone de saisie texte pour l'édition.
    pub edition_input: TextInput,
    /// Motif affiché quand le montant saisi est refusé.
    pub edition_erreur: Option<String>,
}

impl UiState {
    pub fn new() -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            selection: 0,
            list_state,
            edition: None,
            edition_nom_phase: false,
            edition_buffer: String::new(),
            remplacer_au_premier_char: false,
            edition_input: TextInput::new(),
            edition_erreur: None,
        }
    }
}

/// Suffixe affiché après le champ édité quand un motif est présent.
fn motif_suffixe(motif: &Option<String>) -> String {
    motif
        .as_ref()
        .map_or_else(String::new, |m| format!(" — {m}"))
}

/// Parse un montant saisi à la française : virgule décimale et espaces
/// (dont les espaces fines insécables de l'affichage) comme séparateurs de
/// milliers. Un montant négatif est refusé : une allocation négative n'a pas
/// de sens dans le modèle (non alloué = disponible − alloué).
fn parse_montant_saisi(texte: &str) -> Result<Decimal, &'static str> {
    let nettoye: String = texte.chars().filter(|c| !c.is_whitespace()).collect();
    if nettoye.is_empty() {
        return Err("montant vide");
    }
    let montant: Decimal = nettoye
        .replace(',', ".")
        .parse()
        .map_err(|_| "montant illisible")?;
    if montant.is_sign_negative() {
        return Err("montant négatif refusé");
    }
    Ok(montant)
}

/// Borne la sélection sur la liste courante : après une suppression (ou un
/// rechargement), jamais d'index hors liste, jamais de sélection sur une liste
/// vide.
pub fn borner_selection(state: &mut UiState, nombre: usize) {
    let max = nombre.saturating_sub(1);
    if state.selection > max {
        state.selection = max;
        state
            .list_state
            .select((nombre > 0).then_some(state.selection));
    } else if nombre == 0 {
        state.list_state.select(None);
    }
}

/// Démarre la création d'une nouvelle enveloppe (touche N ou clic sur la ligne).
pub fn demarrer_nouvelle_enveloppe(state: &mut UiState) {
    state.edition = Some((String::new(), usize::MAX)); // index MAX = nouvelle
    state.edition_nom_phase = true;
    state.remplacer_au_premier_char = false;
    state.edition_erreur = None;
    state.edition_input = TextInput::new().placeholder("Nom de l'enveloppe");
    state.edition_input.set_focused(true);
}

/// Rend la vue Épargne / Allocations.
pub fn render(
    f: &mut Frame,
    area: Rect,
    state: &mut UiState,
    allocations: Option<&AllocationsView>,
    zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) {
    borner_selection(state, allocations.map_or(0, |a| a.enveloppes.len()));
    let title = "Épargne / Allocations — Ctrl+9 / F9 | ↑↓: naviguer | Entrée: modifier | N: nouvelle | Suppr: supprimer | Échap: retour";
    let block = Block::default().title(title).borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Layout principal : haut (dispo/bloqué), milieu (tableau enveloppes), bas (totaux)
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4), // Zone résumé : dispo + bloqué
            Constraint::Min(8),    // Tableau enveloppes
            Constraint::Length(4), // Totaux alloué / non alloué
        ])
        .split(inner);

    // --- Zone 1 : Résumé épargne disponible + bloquée ---
    if let Some(view) = allocations {
        let dispo_text = format!(
            "Épargne disponible (Livret A + LDD) : {:.2} €",
            view.disponible
        );
        let bloquee_text = format!(
            "Épargne bloquée (PEE, Assurance Vie…) : {:.2} €",
            view.bloquee
        );
        let total_text = format!(
            "Patrimoine épargne total : {:.2} €",
            view.disponible + view.bloquee
        );

        let resume = Paragraph::new(vec![
            Line::from(Span::styled(dispo_text, Style::default().fg(Color::Green))),
            Line::from(Span::styled(
                bloquee_text,
                Style::default().fg(Color::Yellow),
            )),
            Line::from(Span::styled(total_text, Style::default().fg(Color::Cyan))),
        ])
        .alignment(Alignment::Left);
        f.render_widget(resume, chunks[0]);
    } else {
        let loading = Paragraph::new("Chargement des allocations…").alignment(Alignment::Center);
        f.render_widget(loading, chunks[0]);
    }

    // --- Zone 2 : Tableau des enveloppes ---
    let mut items = Vec::new();
    let mut enveloppes_noms = Vec::new();

    if let Some(view) = allocations {
        for (nom, montant) in &view.enveloppes {
            enveloppes_noms.push(nom.clone());
            let pct = if view.total_alloue() > Decimal::ZERO {
                (*montant / view.total_alloue() * Decimal::from(100))
                    .round_dp(1)
                    .to_string()
            } else {
                "0".to_string()
            };
            let is_selected = state.selection == enveloppes_noms.len() - 1;
            let style = if is_selected {
                Style::default()
                    .bg(Color::Blue)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            // En mode édition sur cette ligne
            if let Some((_edition_nom, edition_idx)) = &state.edition {
                if *edition_idx == enveloppes_noms.len() - 1 {
                    let style = if state.edition_erreur.is_some() {
                        Style::default()
                            .bg(Color::Red)
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        style
                    };
                    let edit_display = format!(
                        "▸ {} : {} € [édition…]{}",
                        nom,
                        state.edition_input.value,
                        motif_suffixe(&state.edition_erreur)
                    );
                    items.push(ListItem::new(Line::from(Span::styled(edit_display, style))));
                } else {
                    items.push(ListItem::new(Line::from(Span::styled(
                        format!("  {} : {:.2} € ({}%)", nom, montant, pct),
                        style,
                    ))));
                }
            } else {
                items.push(ListItem::new(Line::from(Span::styled(
                    format!("  {} : {:.2} € ({}%)", nom, montant, pct),
                    style,
                ))));
            }
        }
    }

    // Édition d'une NOUVELLE enveloppe (pas encore dans la liste) : la ligne reste
    // affichée pendant les deux phases (nom, puis montant) — sinon le montant
    // saisi n'apparaît nulle part une fois le nom validé.
    if let Some((edition_nom, edition_idx)) = &state.edition
        && *edition_idx == usize::MAX
    {
        let style = Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD);
        let prompt = if state.edition_nom_phase {
            "Nom de l'enveloppe"
        } else {
            "Montant en €"
        };
        let libelle = if edition_nom.is_empty() {
            "(nouveau)".to_string()
        } else {
            format!("«{edition_nom}»")
        };
        let style = if state.edition_erreur.is_some() {
            Style::default()
                .bg(Color::Red)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            style
        };
        let edit_display = format!(
            "▸ {libelle} {} : {} [Entrée pour valider]{}",
            prompt,
            state.edition_input.value,
            motif_suffixe(&state.edition_erreur)
        );
        items.push(ListItem::new(Line::from(Span::styled(edit_display, style))));
    }

    // Ajouter une ligne pour "Nouvelle enveloppe" si pas en édition
    if state.edition.is_none() {
        items.push(ListItem::new(Line::from(Span::styled(
            "  ➕ Nouvelle enveloppe (N)",
            Style::default().fg(Color::DarkGray),
        ))));
    }

    let nb_items = items.len();
    let list = List::new(items).highlight_style(
        Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );
    f.render_stateful_widget(list, chunks[1], &mut state.list_state);

    // Une zone cliquable par ligne visible (enveloppes puis « Nouvelle enveloppe »),
    // en tenant compte du défilement de la liste.
    let offset = state.list_state.offset();
    for rang in 0..chunks[1].height as usize {
        let index = offset + rang;
        if index >= nb_items {
            break;
        }
        let zone = Rect {
            x: chunks[1].x,
            y: chunks[1].y + rang as u16,
            width: chunks[1].width,
            height: 1,
        };
        zones_cliquables.push((zone, ActionClique::EpargneLigne(index)));
    }

    // --- Zone 3 : Totaux ---
    if let Some(view) = allocations {
        let non_alloue = view.non_alloue();
        let non_alloue_style = if non_alloue < Decimal::ZERO {
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Green)
        };

        let totaux = Paragraph::new(vec![
            Line::from(vec![
                Span::raw("Total alloué : "),
                Span::styled(
                    format!("{:.2} €", view.total_alloue()),
                    Style::default().fg(Color::Cyan),
                ),
            ]),
            Line::from(vec![
                Span::raw("Non alloué   : "),
                Span::styled(format!("{:.2} €", non_alloue), non_alloue_style),
            ]),
        ])
        .alignment(Alignment::Left);
        f.render_widget(totaux, chunks[2]);
    }
}

/// Gère un événement clavier pour l'onglet Épargne / Allocations.
///
/// Retourne `Some(Action)` si une action doit être traitée par l'App,
/// `None` si la touche a été consommée (ex: saisie dans le buffer d'édition).
pub fn on_key(
    key: crossterm::event::KeyEvent,
    state: &mut UiState,
    allocations: Option<&AllocationsView>,
) -> Option<Action> {
    use crossterm::event::KeyCode;

    borner_selection(state, allocations.map_or(0, |a| a.enveloppes.len()));

    // Champ prérempli avec le montant courant : la première frappe repart de
    // zéro (sinon la saisie se colle à l'ancienne valeur).
    if state.remplacer_au_premier_char {
        state.remplacer_au_premier_char = false;
        if let KeyCode::Char(_) = key.code {
            state.edition_input = TextInput::new().placeholder("Montant en €");
            state.edition_input.set_focused(true);
            state.edition_input.on_key(key);
            state.edition_erreur = None;
            return None;
        }
    }

    // Si on est en mode édition inline
    if let Some((nom, idx)) = &mut state.edition {
        let is_new = *idx == usize::MAX;

        // Gérer la saisie via TextInput (toute frappe efface le motif d'erreur).
        if state.edition_input.on_key(key) {
            state.edition_erreur = None;
            return None;
        }
        match key.code {
            KeyCode::Enter => {
                if is_new && state.edition_nom_phase {
                    // Phase 1 → 2 : nom saisi, passer à la saisie du montant
                    let nom_saisi = state.edition_input.value.trim();
                    if nom_saisi.is_empty() {
                        return None; // Nom vide : reste en phase 1
                    }
                    *nom = nom_saisi.to_string();
                    state.edition_nom_phase = false;
                    state.edition_erreur = None;
                    state.edition_input = TextInput::new().placeholder("Montant en €");
                    state.edition_input.set_focused(true);
                    return None;
                }

                // Valider : parser le montant et écrire (phase 2 pour nouveau, ou édition existante)
                let montant_str = state.edition_input.value.trim();
                match parse_montant_saisi(montant_str) {
                    Ok(montant) => {
                        let nom_clone = nom.clone();
                        state.edition = None;
                        state.edition_nom_phase = false;
                        state.remplacer_au_premier_char = false;
                        state.edition_erreur = None;
                        state.edition_input = TextInput::new();
                        Some(Action::EcrireAllocation(nom_clone, montant))
                    }
                    Err(motif) => {
                        // Montant refusé : rester en édition, texte conservé.
                        state.edition_erreur = Some(motif.to_string());
                        None
                    }
                }
            }
            KeyCode::Esc => {
                // Annuler l'édition
                state.edition = None;
                state.edition_nom_phase = false;
                state.remplacer_au_premier_char = false;
                state.edition_erreur = None;
                state.edition_input = TextInput::new();
                None
            }
            _ => None,
        }
    } else {
        // Mode normal (pas d'édition)
        match key.code {
            KeyCode::Up => {
                if state.selection > 0 {
                    state.selection -= 1;
                    state.list_state.select(Some(state.selection));
                }
                None
            }
            KeyCode::Down => {
                let max = allocations.map_or(0, |a| a.enveloppes.len());
                if state.selection + 1 < max {
                    state.selection += 1;
                    state.list_state.select(Some(state.selection));
                }
                None
            }
            KeyCode::Enter => {
                // Entrer en mode édition sur l'enveloppe sélectionnée
                if let Some(view) = allocations {
                    let enveloppes: Vec<_> = view.enveloppes.keys().cloned().collect();
                    if let Some(nom) = enveloppes.get(state.selection) {
                        state.edition = Some((nom.clone(), state.selection));
                        state.edition_nom_phase = false; // Directement phase montant pour existantes
                        state.remplacer_au_premier_char = true;
                        state.edition_erreur = None;
                        state.edition_input = TextInput::with_value(
                            view.enveloppes
                                .get(nom)
                                .map(|m| m.to_string())
                                .unwrap_or_default(),
                        );
                        state.edition_input.set_focused(true);
                    }
                }
                None
            }
            KeyCode::Char('n') | KeyCode::Char('N') => {
                demarrer_nouvelle_enveloppe(state);
                None
            }
            KeyCode::Delete => {
                // Supprimer l'enveloppe sélectionnée
                if let Some(view) = allocations {
                    let enveloppes: Vec<_> = view.enveloppes.keys().cloned().collect();
                    if let Some(nom) = enveloppes.get(state.selection) {
                        return Some(Action::SupprimerAllocation(nom.clone()));
                    }
                }
                None
            }
            KeyCode::Esc => {
                // Échap = retour au tableau de bord
                Some(Action::RetourDashboard)
            }
            _ => None,
        }
    }
}

/// Liste des raccourcis clavier de l'onglet Épargne / Allocations.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    use crate::views::aide::{Categorie, Raccourci};
    vec![
        Raccourci::new("↑ / ↓", "Déplacer la sélection", Categorie::Navigation),
        Raccourci::new("n", "Nouvelle enveloppe", Categorie::Actions),
        Raccourci::new("Suppr", "Supprimer l'enveloppe", Categorie::Actions),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyModifiers};
    use rust_decimal_macros::dec;

    #[test]
    fn ui_state_new_initializes_correctly() {
        let state = UiState::new();
        assert_eq!(state.selection, 0);
        assert!(state.edition.is_none());
        assert!(!state.edition_nom_phase);
        assert!(state.edition_input.value.is_empty());
    }

    #[test]
    fn selection_bornee_apres_suppression() {
        // spec: epargne-allocations/Suppression physique d'une enveloppe/Dernière enveloppe de la liste
        let mut state = UiState::new();
        state.selection = 5;
        state.list_state.select(Some(5));

        borner_selection(&mut state, 2);
        assert_eq!(
            state.selection, 1,
            "sélection ramenée sur la dernière ligne"
        );
        assert_eq!(state.list_state.selected(), Some(1));

        borner_selection(&mut state, 0);
        assert_eq!(state.selection, 0, "liste vide : aucun index");
        assert_eq!(state.list_state.selected(), None);
    }

    #[test]
    fn on_key_up_down_changes_selection() {
        let mut state = UiState::new();
        let view = AllocationsView {
            enveloppes: {
                let mut m = std::collections::BTreeMap::new();
                m.insert("Vacances".to_string(), dec!(2400));
                m.insert("Auto".to_string(), dec!(1200));
                m
            },
            disponible: dec!(30069),
            bloquee: dec!(0),
        };

        // Down
        on_key(
            crossterm::event::KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert_eq!(state.selection, 1);

        // Up
        on_key(
            crossterm::event::KeyEvent::new(KeyCode::Up, KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert_eq!(state.selection, 0);
    }

    #[test]
    fn on_key_enter_starts_edition() {
        let mut state = UiState::new();
        let view = AllocationsView {
            enveloppes: {
                let mut m = std::collections::BTreeMap::new();
                m.insert("Vacances".to_string(), dec!(2400));
                m
            },
            disponible: dec!(30069),
            bloquee: dec!(0),
        };

        let action = on_key(
            crossterm::event::KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert!(action.is_none()); // Consommé, pas d'action à remonter
        assert!(state.edition.is_some());
        assert_eq!(state.edition.as_ref().unwrap().0, "Vacances");
    }

    #[test]
    fn on_key_new_envelope_complete_flow() {
        let mut state = UiState::new();
        let view = AllocationsView {
            enveloppes: {
                let mut m = std::collections::BTreeMap::new();
                m.insert("Vacances".to_string(), dec!(2400));
                m
            },
            disponible: dec!(30069),
            bloquee: dec!(0),
        };

        // 1. Press 'n' to create new envelope
        let action = on_key(
            crossterm::event::KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert!(action.is_none());
        assert!(state.edition.is_some());
        assert_eq!(state.edition.as_ref().unwrap().0, "");
        assert!(state.edition_nom_phase);
        assert_eq!(state.edition_input.value, "");
        assert!(state.edition_input.focused);

        // 2. Type name "Voiture"
        for c in "Voiture".chars() {
            let action = on_key(
                crossterm::event::KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE),
                &mut state,
                Some(&view),
            );
            assert!(action.is_none());
        }
        assert_eq!(state.edition_input.value, "Voiture");

        // 3. Press Enter to confirm name (phase 1 -> 2)
        let action = on_key(
            crossterm::event::KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert!(action.is_none());
        assert!(!state.edition_nom_phase);
        assert_eq!(state.edition.as_ref().unwrap().0, "Voiture");
        assert_eq!(
            state.edition_input.placeholder.as_deref(),
            Some("Montant en €")
        );
        assert!(state.edition_input.focused);

        // 4. Type amount "15000"
        for c in "15000".chars() {
            let action = on_key(
                crossterm::event::KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE),
                &mut state,
                Some(&view),
            );
            assert!(action.is_none());
        }
        assert_eq!(state.edition_input.value, "15000");

        // 5. Press Enter to confirm amount - should return EcrireAllocation action
        let action = on_key(
            crossterm::event::KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert!(
            matches!(action, Some(Action::EcrireAllocation(nom, montant)) if nom == "Voiture" && montant == dec!(15000))
        );
        assert!(state.edition.is_none());
        assert!(!state.edition_nom_phase);
    }

    #[test]
    fn on_key_new_envelope_cancel_with_esc() {
        let mut state = UiState::new();
        let view = AllocationsView {
            enveloppes: std::collections::BTreeMap::new(),
            disponible: dec!(30069),
            bloquee: dec!(0),
        };

        // Press 'n' to create new envelope
        on_key(
            crossterm::event::KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert!(state.edition.is_some());
        assert!(state.edition_nom_phase);

        // Press Esc to cancel
        let action = on_key(
            crossterm::event::KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert!(action.is_none());
        assert!(state.edition.is_none());
        assert!(!state.edition_nom_phase);
    }

    #[test]
    fn on_key_new_envelope_empty_name_stays_in_phase1() {
        let mut state = UiState::new();
        let view = AllocationsView {
            enveloppes: std::collections::BTreeMap::new(),
            disponible: dec!(30069),
            bloquee: dec!(0),
        };

        // Press 'n' to create new envelope
        on_key(
            crossterm::event::KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );

        // Press Enter without typing name
        let action = on_key(
            crossterm::event::KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
            Some(&view),
        );
        assert!(action.is_none());
        assert!(state.edition.is_some());
        assert!(state.edition_nom_phase); // Still in phase 1
        assert_eq!(state.edition.as_ref().unwrap().0, ""); // Name still empty
    }
}
