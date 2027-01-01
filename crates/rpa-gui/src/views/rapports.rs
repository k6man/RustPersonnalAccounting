//! Écran Rapports (TUI).
//!
//! Cinq éléments exigés par `analyser-annee/Écran Rapports` : synthèse de
//! l'année, heatmap catégories × mois, comparaison N vs N−1, revenus et
//! variation d'épargne (dans la synthèse), taux d'épargne.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph, Row, Table},
};

use rust_decimal::Decimal;

use crate::app::ActionClique;
use crate::fmt::eur;
use crate::viewmodel::RapportsData;

const MOIS: [&str; 12] = [
    "Jan", "Fév", "Mar", "Avr", "Mai", "Juin", "Juil", "Aoû", "Sep", "Oct", "Nov", "Déc",
];

/// Dessine l'écran rapports dans la zone `area`.
pub fn afficher(
    f: &mut Frame,
    area: Rect,
    donnees: &RapportsData,
    _zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) {
    // 1. Synthèse de l'année. Les montants sont calculés avant le layout pour
    // dimensionner la zone : 3 lignes + le taux d'épargne éventuel, plus les
    // 2 bordures du bloc.
    let revenus = donnees.revenus_annee();
    let depenses = donnees.depenses_annee();
    let epargne = donnees.epargne_annee();
    let taux = donnees.taux_epargne();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            // Synthèse : 5 lignes sans taux, 6 avec (3 ou 4 items + 2 bordures).
            Constraint::Length(if taux.is_some() { 6 } else { 5 }),
            Constraint::Min(10), // heatmap catégories × mois
            // Comparaison : 12 mois + 1 en-tête + 2 bordures = 15 lignes.
            Constraint::Length(15),
            Constraint::Min(6), // dépenses / revenus par mois
        ])
        .split(area);

    let mut synthese = vec![
        ListItem::new(format!("  Revenus       : {}", eur(revenus))),
        ListItem::new(format!("  Dépenses      : {}", eur(depenses))),
        ListItem::new(format!("  Épargne nette : {}", eur(epargne))),
    ];
    // Sans revenu, le taux n'a pas de sens : la ligne disparaît (spec
    // analyser-annee/Taux d'épargne) au lieu d'afficher 0,0 %.
    if let Some(taux) = taux {
        synthese.push(ListItem::new(format!(
            "  Taux d'épargne: {:.1} %",
            (taux * Decimal::from(100)).try_into().unwrap_or(0.0)
        )));
    }
    let liste = List::new(synthese).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Synthèse de l'année "),
    );
    f.render_widget(liste, chunks[0]);

    // 2. Heatmap catégories × mois : catégories triées par total annuel
    // décroissant, une cellule = un glyphe selon le quartile du maximum
    // mensuel de la matrice.
    let mut categories: Vec<(&String, Decimal)> = donnees
        .depenses_categories
        .iter()
        .map(|(categorie, mois)| (categorie, mois.iter().sum()))
        .collect();
    categories.sort_by(|(nom_a, total_a), (nom_b, total_b)| {
        total_b.cmp(total_a).then_with(|| nom_a.cmp(nom_b))
    });
    let maximum = donnees
        .depenses_categories
        .values()
        .flat_map(|mois| mois.iter())
        .copied()
        .max()
        .unwrap_or_default();

    let lignes_visibles = usize::from(chunks[1].height.saturating_sub(3));
    let heatmap_rows: Vec<Row> = categories
        .iter()
        .take(lignes_visibles)
        .map(|(categorie, total)| {
            let nom = if categorie.chars().count() > 24 {
                let tronque: String = categorie.chars().take(21).collect();
                format!("{tronque}...")
            } else {
                (*categorie).clone()
            };
            let mut cellules = vec![format!("{nom} ({})", eur(*total))];
            let mois = &donnees.depenses_categories[*categorie];
            cellules.extend(mois.iter().map(|valeur| {
                if valeur.is_zero() || maximum.is_zero() {
                    " ".to_string()
                } else {
                    let part = *valeur * Decimal::from(4) / maximum;
                    let glyphe = if part < Decimal::ONE {
                        '░'
                    } else if part < Decimal::from(2) {
                        '▒'
                    } else if part < Decimal::from(3) {
                        '▓'
                    } else {
                        '█'
                    };
                    glyphe.to_string()
                }
            }));
            Row::new(cellules)
        })
        .collect();
    let mut colonnes = vec![Constraint::Percentage(26)];
    colonnes.extend(std::iter::repeat_n(Constraint::Percentage(6), 12));
    let heatmap = Table::new(heatmap_rows, colonnes)
        .header(
            Row::new(
                std::iter::once("Catégorie".to_string())
                    .chain(MOIS.iter().map(|m| (*m).to_string()))
                    .collect::<Vec<_>>(),
            )
            .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Dépenses par catégorie — {} ", donnees.annee)),
        )
        .column_spacing(1);
    f.render_widget(heatmap, chunks[1]);

    // 3. Comparaison N vs N−1 en barres (mois, N, N−1, écart, pourcentage).
    match &donnees.depenses_annee_precedente {
        Some(precedent) => {
            let rows: Vec<Row> = (0..12)
                .map(|m| {
                    let courant = donnees.depenses_mois[m];
                    let avant = precedent[m];
                    let ecart = courant - avant;
                    let pourcentage = if avant.is_zero() {
                        "–".to_string()
                    } else {
                        format!(
                            "{:.0} %",
                            (ecart * Decimal::from(100) / avant)
                                .trunc()
                                .try_into()
                                .unwrap_or(0.0)
                        )
                    };
                    Row::new(vec![
                        MOIS[m].to_string(),
                        eur(courant),
                        eur(avant),
                        eur(ecart),
                        pourcentage,
                    ])
                })
                .collect();
            let tableau = Table::new(
                rows,
                [
                    Constraint::Length(6),
                    Constraint::Length(15),
                    Constraint::Length(15),
                    Constraint::Length(15),
                    Constraint::Length(8),
                ],
            )
            .header(
                Row::new(vec!["Mois", "N", "N−1", "Écart", "%"])
                    .style(Style::default().add_modifier(Modifier::BOLD)),
            )
            .block(Block::default().borders(Borders::ALL).title(format!(
                " {} vs {} ",
                donnees.annee,
                donnees.annee - 1
            )))
            .column_spacing(1);
            f.render_widget(tableau, chunks[2]);
        }
        None => {
            let message = Paragraph::new(format!(
                " Aucune dépense en {} : comparaison indisponible.",
                donnees.annee - 1
            ))
            .block(Block::default().borders(Borders::ALL).title(format!(
                " {} vs {} ",
                donnees.annee,
                donnees.annee - 1
            )))
            .style(Style::default().fg(Color::Gray));
            f.render_widget(message, chunks[2]);
        }
    }

    // 4. Dépenses par mois (tableau simple).
    let rows: Vec<Row> = (0..12)
        .map(|m| {
            Row::new(vec![
                MOIS[m].to_string(),
                eur(donnees.depenses_mois[m]),
                eur(donnees.revenus_mois[m]),
            ])
        })
        .collect();
    let tableau = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Length(15),
            Constraint::Length(15),
        ],
    )
    .header(
        Row::new(vec!["Mois", "Dépenses", "Revenus"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Dépenses / Revenus par mois "),
    )
    .column_spacing(1);
    f.render_widget(tableau, chunks[3]);
}

/// Liste des raccourcis clavier de l'onglet Rapports.
///
/// Aucun raccourci spécifique : l'écran est en lecture seule. La heatmap ne
/// défile pas — les catégories au-delà de la fenêtre ne sont pas
/// accessibles ; un défilement serait un nouveau comportement à spécifier.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    vec![]
}
