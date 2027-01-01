//! Écran Tableau de bord (TUI).

use crossterm::event::KeyEvent;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph, Row, Sparkline, Table},
};

use crate::app::ActionClique;
use crate::fmt::eur;
use crate::viewmodel::{DashboardData, EtatJauge};
use rust_decimal::Decimal;

/// Action utilisateur retournée par l'écran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionDashboard {
    /// Aucune action.
    Aucun,
}

/// Couleur selon l'état d'une jauge.
fn couleur_etat(etat: EtatJauge) -> Color {
    match etat {
        EtatJauge::Ok => Color::Green,
        EtatJauge::Alerte => Color::Yellow,
        EtatJauge::Depassement => Color::Red,
    }
}

/// État de l'écran Tableau de bord : défilement du tableau « Budget vs
/// réel » (↑/↓, Page↑/Page↓, molette).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiState {
    /// Première ligne de données affichée (offset de défilement).
    pub defilement: usize,
    /// Nombre de lignes de données visibles, mesuré au dernier rendu —
    /// utilisé par [`on_key`] entre deux dessins.
    pub visibles: usize,
}

impl UiState {
    /// Défile de `delta` lignes (positif : vers le bas), borné à
    /// `[0, nb_total − visibles]`. Un `visibles` de 0 (terminal minuscule)
    /// est traité comme 1 : le défilement reste utilisable.
    pub fn defiler(&mut self, nb_total: usize, delta: isize) {
        let visibles = self.visibles.max(1);
        let max = nb_total.saturating_sub(visibles);
        let actuel = self.defilement.min(max) as isize;
        let cible = actuel + delta;
        self.defilement = cible.clamp(0, max as isize) as usize;
    }
}

/// Gère le clavier du Tableau de bord : le tableau « Budget vs réel »
/// défile avec ↑/↓ et Page↑/Page↓. Retourne `true` si la touche est
/// consommée (les commandes globales q/r/l/Esc ne le sont pas).
pub fn on_key(key: KeyEvent, etat: &mut UiState, nb_total: usize) -> bool {
    use crossterm::event::KeyCode;

    match key.code {
        KeyCode::Up => {
            etat.defiler(nb_total, -1);
            true
        }
        KeyCode::Down => {
            etat.defiler(nb_total, 1);
            true
        }
        KeyCode::PageUp => {
            let delta = -(etat.visibles.max(1) as isize);
            etat.defiler(nb_total, delta);
            true
        }
        KeyCode::PageDown => {
            let delta = etat.visibles.max(1) as isize;
            etat.defiler(nb_total, delta);
            true
        }
        _ => false,
    }
}

/// Dessine le tableau de bord dans la zone `area` (jamais la frame entière :
/// la barre d'onglets et l'en-tête sont au-dessus).
pub fn afficher(
    f: &mut Frame,
    area: Rect,
    donnees: &DashboardData,
    etat: &mut UiState,
    _zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) -> Option<ActionDashboard> {
    // La courbe du patrimoine n'apparaît que si le terminal peut la loger :
    // sur une hauteur courte, la table budget vs réel (l'information
    // principale du mois) reste visible.
    let avec_courbe = area.height >= 34;
    let mut contraintes = vec![
        Constraint::Length(6),  // soldes
        Constraint::Length(12), // jauges
        Constraint::Length(3),  // patrimoine net
    ];
    if avec_courbe {
        contraintes.push(Constraint::Length(6));
    }
    contraintes.push(Constraint::Min(0)); // budget vs réel
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(contraintes)
        .split(area);
    let index_budget = if avec_courbe { 4 } else { 3 };

    // 1. Soldes des comptes clés.
    let soldes = vec![
        ListItem::new(format!(
            "  Compte courant   : {}",
            donnees.solde_cc.map_or("–".to_string(), eur)
        )),
        ListItem::new(format!(
            "  Livret A         : {}",
            donnees.solde_livret_a.map_or("–".to_string(), eur)
        )),
        ListItem::new(format!(
            "  LDD              : {}",
            donnees.solde_ldd.map_or("–".to_string(), eur)
        )),
    ];
    let liste_soldes =
        List::new(soldes).block(Block::default().borders(Borders::ALL).title(" Soldes "));
    f.render_widget(liste_soldes, chunks[0]);

    // 2. Jauges de plafond.
    let jauges_items: Vec<ListItem> = donnees
        .jauges
        .iter()
        .map(|jauge| {
            let fraction = EtatJauge::fraction(&EtatJauge::Ok, jauge.courant, jauge.plafond);
            let etat_str = match jauge.etat {
                EtatJauge::Ok => "OK",
                EtatJauge::Alerte => "ALERTE",
                EtatJauge::Depassement => "DEPASSEMENT",
            };
            let couleur = couleur_etat(jauge.etat);
            let nom = if jauge.compte.chars().count() > 20 {
                // Troncature sûre : couper sur frontière de caractère
                // (un slice d'octets paniquerait sur un compte accentué).
                let tronque: String = jauge.compte.chars().take(17).collect();
                format!("{tronque}...")
            } else {
                jauge.compte.clone()
            };
            ListItem::new(format!(
                "  {:>3}% {:<22} {:>10} / {:<10} [{}]",
                (fraction * 100.0) as u32,
                nom,
                eur(jauge.courant),
                eur(jauge.plafond),
                etat_str
            ))
            .style(Style::default().fg(couleur))
        })
        .collect();
    let liste_jauges = List::new(jauges_items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Plafonds d'épargne "),
    );
    f.render_widget(liste_jauges, chunks[1]);

    // 3. Patrimoine net.
    let patrimoine_texte = Paragraph::new(format!(
        " Patrimoine net : {} ",
        eur(donnees.patrimoine_net)
    ))
    .block(Block::default().borders(Borders::ALL))
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );
    f.render_widget(patrimoine_texte, chunks[2]);

    // 4. Courbe du patrimoine (24 derniers points, normalisés min–max pour
    // que la variation reste lisible quel que soit le niveau du patrimoine).
    if avec_courbe && donnees.courbe.is_empty() {
        let vide = Paragraph::new(" Courbe du patrimoine — Aucune donnée ")
            .block(Block::default().borders(Borders::ALL))
            .style(Style::default().fg(Color::Gray));
        f.render_widget(vide, chunks[3]);
    } else if avec_courbe {
        let premiere = donnees
            .courbe
            .first()
            .map_or_else(String::new, |(mois, _)| mois.clone());
        let (dernier, valeur_finale) = donnees
            .courbe
            .last()
            .map_or((String::new(), Decimal::ZERO), |(mois, valeur)| {
                (mois.clone(), *valeur)
            });
        let min = donnees
            .courbe
            .iter()
            .map(|(_, valeur)| *valeur)
            .min()
            .unwrap_or_default();
        let max = donnees
            .courbe
            .iter()
            .map(|(_, valeur)| *valeur)
            .max()
            .unwrap_or_default();
        let etendue = max - min;
        let series: Vec<u64> = donnees
            .courbe
            .iter()
            .map(|(_, valeur)| {
                if etendue.is_zero() {
                    0
                } else {
                    ((valeur - min) * Decimal::from(100) / etendue)
                        .trunc()
                        .try_into()
                        .unwrap_or(0)
                }
            })
            .collect();
        let sparkline = Sparkline::default()
            .data(&series)
            .style(Style::default().fg(Color::Cyan))
            .block(Block::default().borders(Borders::ALL).title(format!(
                " Courbe du patrimoine — {premiere} → {dernier} · {} ",
                eur(valeur_finale)
            )));
        f.render_widget(sparkline, chunks[3]);
    }

    // 5. Budget vs réel du mois courant. Le bas est scindé : la table,
    // puis une bande « solde prévisionnel » d'une ligne.
    let bas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(chunks[index_budget]);

    // Fenêtre de défilement : toutes les lignes sont disponibles (plus de
    // `.take(8)`), la ligne TOTAL reste affichée en bas. La hauteur visible
    // est mesurée ici et réutilisée par `on_key` entre deux dessins.
    let nb_total = donnees.budget_mois.len();
    let visibles = bas[0]
        .height
        .saturating_sub(3) // bordures + en-tête
        .saturating_sub(1) // la ligne TOTAL est toujours affichée
        as usize;
    etat.visibles = visibles;
    etat.defilement = etat
        .defilement
        .min(nb_total.saturating_sub(visibles.max(1)));

    let mut bvr_rows: Vec<Row> = donnees
        .budget_mois
        .iter()
        .skip(etat.defilement)
        .take(visibles)
        .map(|ligne| {
            let depassement = ligne.reel > ligne.budgete;
            let style = if depassement {
                Style::default().fg(Color::Red)
            } else {
                Style::default()
            };
            Row::new(vec![
                format!("{:>10}", eur(ligne.budgete)),
                format!("{:>10}", eur(ligne.reel)),
                format!("{:>10}", eur(ligne.reel - ligne.budgete)),
                ligne.compte.clone(),
            ])
            .style(style)
        })
        .collect();

    // Ligne de total du mois (tous les postes) : même convention de
    // colonnes que les lignes au-dessus, toujours visible en bas du
    // tableau même en défilement.
    if !donnees.budget_mois.is_empty() {
        bvr_rows.push(
            Row::new(vec![
                format!("{:>10}", eur(donnees.total_budgete)),
                format!("{:>10}", eur(donnees.total_reel)),
                format!("{:>10}", eur(donnees.total_reel - donnees.total_budgete)),
                "TOTAL".to_string(),
            ])
            .style(Style::default().add_modifier(Modifier::BOLD)),
        );
    }
    if !bvr_rows.is_empty() {
        // Indicateur de défilement dans le titre quand des lignes sont
        // cachées : « lignes 4–6/12 » (1-based, fenêtre courante).
        let titre = if nb_total > visibles {
            format!(
                " Budget vs réel — {} · lignes {}/{} ",
                donnees.budget_mois_label,
                etat.defilement + 1,
                nb_total
            )
        } else {
            format!(" Budget vs réel — {}", donnees.budget_mois_label)
        };
        let bvr_table = Table::new(
            bvr_rows,
            [
                Constraint::Length(12),
                Constraint::Length(12),
                Constraint::Length(12),
                Constraint::Min(20),
            ],
        )
        .header(
            Row::new(vec!["Budgeté", "Réel", "Écart", "Compte"])
                .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(Block::default().borders(Borders::ALL).title(titre))
        .column_spacing(1);
        f.render_widget(bvr_table, bas[0]);

        // Bande « solde prévisionnel » : combien il restera sur le compte
        // courant à la fin du mois si le budget est respecté. Le revenu
        // déjà encaissé est dans le solde réel ; le reste à dépenser
        // partira encore (le budget ne porte que des postes de dépenses).
        // Seul le reste à dépenser positif part encore : un dépassement est
        // déjà sorti du solde, l'ajouter au prévisionnel le gonflait
        // (1000 de solde, 100 de dépassement → 1100 affiché).
        let reste_a_retirer = donnees.reste_a_depenser.max(Decimal::ZERO);
        let prevu = donnees.solde_cc.map(|solde| solde - reste_a_retirer);
        let texte = match donnees.solde_cc {
            Some(solde) => format!(
                " Solde prévisionnel fin de mois : {} − {} = {} ",
                eur(solde),
                eur(reste_a_retirer),
                eur(prevu.unwrap_or_default())
            ),
            None => " Solde prévisionnel fin de mois : compte courant inconnu ".to_string(),
        };
        let style = if prevu.is_some_and(|p| p < Decimal::ZERO) {
            // Le solde irait en négatif : à voir tout de suite.
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        };
        f.render_widget(Paragraph::new(texte).style(style), bas[1]);
    } else {
        let vide = Paragraph::new("Aucune donnée budgétaire pour ce mois.").block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Budget vs réel — {}", donnees.budget_mois_label)),
        );
        // La zone du budget est chunks[index_budget] : chunks[3] est la
        // courbe quand elle est visible, le message l'écraserait.
        f.render_widget(vide, chunks[index_budget]);
    }

    None
}

/// Liste des raccourcis clavier de l'onglet Tableau de bord.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    use crate::views::aide::{Categorie, Raccourci};
    vec![
        Raccourci::new("↑ / ↓", "Défiler le tableau", Categorie::Navigation),
        Raccourci::new("PageUp/Down", "Défiler par page", Categorie::Navigation),
        Raccourci::new("Molette", "Défiler", Categorie::Navigation),
        Raccourci::new("n", "Nouvelle transaction", Categorie::Actions),
    ]
}
