//! Écran Graphiques (TUI).
//!
//! Trois mini-onglets :
//! 1. Répartition des dépenses (top 8 + « Autres ») — bascule année/mois
//! 2. Cascade annuelle (identité comptable : Revenus − Dépenses = Δ patrimoine)
//! 3. Budget vs réel du mois (barres groupées)

use crossterm::event::KeyEvent;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph, Row, Table},
};

use crate::app::ActionClique;
use crate::fmt::eur;
use crate::viewmodel::{GraphesData, UiData};

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

/// Action utilisateur retournée par l'écran graphiques.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionGraphiques {
    /// Aucune action.
    Aucun,
    /// Changer le mini-onglet actif (0 = répartition, 1 = cascade, 2 = budget vs réel).
    ChangerOnglet(usize),
    /// Bascule année/mois pour la répartition.
    BasculeRepartition,
}

/// État de l'écran graphiques (mini-onglet + période).
#[derive(Debug, Clone, Default)]
pub struct UiState {
    pub onglet: usize,
    pub annee: i16,
    pub mois: Option<u8>,
    /// Pour la répartition : bascule année (false) / mois (true).
    pub repartition_mois: bool,
}

impl UiState {
    pub fn nouveau() -> Self {
        Self::default()
    }

    /// Passe au mini-onglet suivant.
    pub fn onglet_suivant(&mut self) {
        self.onglet = (self.onglet + 1).min(2);
    }

    /// Passe au mini-onglet précédent.
    pub fn onglet_precedent(&mut self) {
        if self.onglet > 0 {
            self.onglet -= 1;
        }
    }

    /// Bascule année/mois pour la répartition.
    pub fn bascule_repartition(&mut self) {
        self.repartition_mois = !self.repartition_mois;
    }
}

/// Dessine l'écran graphiques dans la zone `area`.
pub fn afficher(
    f: &mut Frame,
    area: Rect,
    donnees: &UiData,
    etat: &mut UiState,
    zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) {
    let graphes = &donnees.graphiques;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5), // mini-onglets (3 items + bordures)
            Constraint::Min(0),    // contenu
        ])
        .split(area);

    // Mini-onglets : Répartition / Cascade / Budget vs réel, empilés
    // verticalement dans le bloc (un item par rangée intérieure).
    let onglets = ["Répartition", "Cascade", "Budget vs réel"];
    let items: Vec<ListItem> = onglets
        .iter()
        .enumerate()
        .map(|(i, nom)| {
            let style = if i == etat.onglet {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            let suffix = if i == 0 && etat.repartition_mois {
                " (mois)"
            } else if i == 0 {
                " (année)"
            } else {
                ""
            };
            ListItem::new(format!(
                " {ctrl} {nom}{suffix}",
                ctrl = i + 1,
                nom = nom,
                suffix = suffix
            ))
            .style(style)
        })
        .collect();
    let liste = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Mini-onglets (←/→ ou 1..3, t = bascule année/mois) "),
        )
        .style(Style::default().fg(Color::Gray));
    f.render_widget(liste, chunks[0]);

    // Zones cliquables : une rangée intérieure par mini-onglet (le rendu
    // empile les items verticalement, un par ligne).
    for i in 0..onglets.len() {
        let y = chunks[0].top() + 1 + i as u16;
        if y >= chunks[0].bottom().saturating_sub(1) {
            break;
        }
        zones_cliquables.push((
            Rect::new(
                chunks[0].left() + 1,
                y,
                chunks[0].width.saturating_sub(2),
                1,
            ),
            ActionClique::GraphiquesOnglet(i),
        ));
    }

    // Contenu selon l'onglet — rendu strictement sous les mini-onglets.
    match etat.onglet {
        0 => afficher_repartition(f, graphes, etat, chunks[1]),
        1 => afficher_cascade(f, graphes, chunks[1]),
        _ => afficher_budget_vs_reel(f, donnees, chunks[1]),
    }
}

/// Parts entières sommant à 100 (plus fort reste) : `as u32` tronquait
/// chaque part et affichait 99 % pour 3 × 33,3 %.
#[must_use]
fn parts_pourcent(montants: &[Decimal], total: Decimal) -> Vec<u32> {
    if montants.is_empty() || total.is_zero() {
        return vec![0; montants.len()];
    }
    let exactes: Vec<Decimal> = montants
        .iter()
        .map(|montant| *montant * Decimal::from(100) / total)
        .collect();
    let mut entiers: Vec<u32> = exactes
        .iter()
        .map(|part| part.trunc().to_u32().unwrap_or(0))
        .collect();
    let somme: u32 = entiers.iter().sum();
    let mut fractions: Vec<(usize, Decimal)> = exactes
        .iter()
        .enumerate()
        .map(|(index, part)| (index, *part - part.trunc()))
        .collect();
    fractions.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if !fractions.is_empty() {
        for rang in 0..100u32.saturating_sub(somme) as usize {
            entiers[fractions[rang % fractions.len()].0] += 1;
        }
    }
    entiers
}

/// Répartition des dépenses (top 8 + Autres).
fn afficher_repartition(f: &mut Frame, graphes: &GraphesData, etat: &UiState, area: Rect) {
    let lignes = if etat.repartition_mois {
        &graphes.repartition_mois
    } else {
        &graphes.repartition_annee
    };

    let total: Decimal = lignes.iter().map(|(_, m)| *m).sum();
    let montants: Vec<Decimal> = lignes.iter().map(|(_, m)| *m).collect();
    let parts = parts_pourcent(&montants, total);

    let rows: Vec<Row> = lignes
        .iter()
        .zip(parts.iter())
        .map(|((categorie, montant), pct)| {
            let pct = *pct;
            Row::new(vec![
                categorie.clone(),
                eur(*montant).to_string(),
                format!("{pct}%"),
                "█".repeat(pct as usize / 2),
            ])
        })
        .collect();

    let titre = if etat.repartition_mois {
        " Répartition des dépenses — mois courant "
    } else {
        " Répartition des dépenses — année "
    };

    let tableau = Table::new(
        rows,
        [
            Constraint::Length(30),
            Constraint::Length(15),
            Constraint::Length(8),
            Constraint::Length(30),
        ],
    )
    .header(
        Row::new(vec!["Catégorie", "Montant", "%", "Barre"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(Block::default().borders(Borders::ALL).title(titre))
    .column_spacing(1);

    f.render_widget(tableau, area);
}

/// Cascade annuelle (identité comptable).
fn afficher_cascade(f: &mut Frame, graphes: &GraphesData, area: Rect) {
    let rows = vec![
        Row::new(vec![
            "Revenus".to_string(),
            eur(graphes.cascade.revenus).to_string(),
        ]),
        Row::new(vec![
            "Dépenses".to_string(),
            format!("-{}", eur(graphes.cascade.depenses).to_string()),
        ]),
        Row::new(vec![
            "Δ patrimoine".to_string(),
            eur(graphes.cascade.variation_patrimoine).to_string(),
        ]),
        Row::new(vec![
            "Épargne (info)".to_string(),
            eur(graphes.cascade.epargne).to_string(),
        ]),
    ];

    let tableau = Table::new(rows, [Constraint::Length(20), Constraint::Length(15)])
        .header(
            Row::new(vec!["Poste", "Montant"]).style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Cascade annuelle — identité comptable "),
        )
        .column_spacing(1);

    f.render_widget(tableau, area);
}

/// Budget vs réel du mois (2 barres groupées).
fn afficher_budget_vs_reel(f: &mut Frame, donnees: &UiData, area: Rect) {
    let lignes = &donnees.tableau_de_bord.budget_mois;
    if lignes.is_empty() {
        let vide = Paragraph::new("Aucune donnée budgétaire pour ce mois.")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Budget vs réel — mois courant "),
            )
            .style(Style::default().fg(Color::Yellow));
        f.render_widget(vide, area);
        return;
    }

    let rows: Vec<Row> = lignes
        .iter()
        .take(8)
        .map(|ligne| {
            let depasse = ligne.reel > ligne.budgete;
            let style = if depasse {
                Style::default().fg(Color::Red)
            } else {
                Style::default()
            };
            Row::new(vec![
                ligne.compte.clone(),
                eur(ligne.budgete).to_string(),
                eur(ligne.reel).to_string(),
                eur(ligne.ecart()).to_string(),
            ])
            .style(style)
        })
        .collect();

    let tableau = Table::new(
        rows,
        [
            Constraint::Length(28),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(12),
        ],
    )
    .header(
        Row::new(vec!["Poste", "Budgeté", "Réel", "Écart"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(Block::default().borders(Borders::ALL).title(format!(
        " Budget vs réel — {} ",
        donnees.tableau_de_bord.budget_mois_label
    )))
    .column_spacing(1);

    f.render_widget(tableau, area);
}

/// Gère un événement clavier pour le graphiques.
pub fn on_key(key: KeyEvent, etat: &mut UiState) -> Option<ActionGraphiques> {
    use crossterm::event::KeyCode;

    match key.code {
        KeyCode::Left => {
            etat.onglet_precedent();
            None
        }
        KeyCode::Right => {
            etat.onglet_suivant();
            None
        }
        KeyCode::Char('t') => {
            etat.bascule_repartition();
            None
        }
        KeyCode::Char('1') => {
            etat.onglet = 0;
            None
        }
        KeyCode::Char('2') => {
            etat.onglet = 1;
            None
        }
        KeyCode::Char('3') => {
            etat.onglet = 2;
            None
        }
        _ => None,
    }
}

// La souris est routée par `App::on_mouse` via les zones cliquables
// enregistrées au rendu (`ActionClique::GraphiquesOnglet`) — pas de
// gestion souris ici, les coordonnées y sont déjà connues de l'app.

/// Liste des raccourcis clavier de l'onglet Graphiques.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    use crate::views::aide::{Categorie, Raccourci};
    vec![
        Raccourci::new("← / →", "Changer d'onglet graphique", Categorie::Navigation),
        Raccourci::new("Tab", "Basculer la répartition", Categorie::Actions),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_somment_a_cent() {
        let parts = parts_pourcent(
            &[Decimal::from(1), Decimal::from(1), Decimal::from(1)],
            Decimal::from(3),
        );
        assert_eq!(parts, vec![34, 33, 33]);
    }

    #[test]
    fn parts_total_nul() {
        assert_eq!(parts_pourcent(&[Decimal::ZERO], Decimal::ZERO), vec![0]);
    }
}
