//! Écran Budget (TUI) : grille postes × 12 mois.
//!
//! Affiche les lignes budgétaires avec budget et réel par mois, les totaux
//! par ligne (année) et les écarts. Les cellules de budget sont éditables
//! (navigation avec Tab, saisie directe, entrée pour valider).

use crossterm::event::KeyEvent;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, Wrap},
};
use std::collections::{BTreeMap, BTreeSet};

use crate::app::ActionClique;
use crate::fmt::{eur, nombre};
use crate::widgets::text_input::TextInput;
use rpa_budget::{ApercuCellule, BudgetGrid, DirectiveBudget};
use rust_decimal::Decimal;
use rustledger_core::NaiveDate;

/// Action utilisateur retournée par l'écran budget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionBudget {
    /// Aucune action.
    Aucun,
    /// Modifier une cellule budgétaire.
    Cellule {
        annee: i16,
        date: NaiveDate,
        compte: String,
        /// Devise de la ligne éditée (deux lignes de même compte en devises
        /// différentes restent distinctes).
        devise: String,
        montant: Decimal,
    },
    /// Commentaire d'une ligne (compte) : texte vide = suppression.
    Commentaire {
        annee: i16,
        compte: String,
        texte: String,
    },
    /// Générer l'année cible par duplication.
    GenererAnnee {
        source: i16,
        cible: i16,
        pourcent: Decimal,
        pas: Decimal,
    },
    /// Basculer le rollover d'une famille.
    BasculerRollover(String),
}

/// État de l'écran budget (année sélectionnée, cellule active, défilement).
#[derive(Debug, Clone, Default)]
pub struct UiState {
    pub annee: i16,
    /// Ligne sélectionnée dans la grille.
    pub ligne_selectionne: usize,
    /// Mois sélectionné (0..=11).
    pub mois_selectionne: usize,
    /// Posting sélectionné dans la ligne.
    pub posting_selectionne: usize,
    /// Édition de cellule en cours (toutes les touches y vont) — `None`
    /// hors édition. Validée par Entrée uniquement : tant qu'elle est
    /// ouverte, aucune écriture n'a lieu.
    pub edition: Option<EditionCellule>,
    /// Édition du commentaire de la ligne sélectionnée (toutes les touches
    /// y vont) — `None` hors édition. Validée par Entrée, annulée par Esc ;
    /// texte vide (après nettoyage) = suppression du commentaire.
    pub edition_commentaire: Option<EditionCommentaire>,
    /// Diff de confirmation en attente : présenté avant tout envoi de
    /// commande d'écriture d'une cellule. `None` = rien en attente.
    pub confirmation: Option<ConfirmationDiff>,
    /// Modale de duplication vers l'année suivante (pourcentage, pas).
    pub duplication: Option<EditionDuplication>,
    /// Première ligne de données affichée (offset de défilement vertical).
    pub defilement: usize,
    /// Nombre de lignes de données visibles, mesuré au dernier rendu —
    /// utilisé par le routage clavier entre deux dessins.
    pub visibles: usize,
}

/// Édition d'une cellule budgétaire.
#[derive(Debug, Clone)]
pub struct EditionCellule {
    /// Ligne de la grille en cours d'édition.
    pub ligne: usize,
    /// Mois (0..=11) de la cellule en cours d'édition.
    pub mois: usize,
    /// Champ de saisie du montant, pré-rempli avec la **part propre** brute
    /// de la ligne (jamais l'agrégat affiché ni une valeur proratisée).
    pub input: TextInput,
    /// Une directive prend effet après le 1er du mois : la saisie ne couvre
    /// que le début du mois, un second Entrée confirme.
    pub avertissement_mixte: bool,
}

/// Édition du commentaire d'une ligne budgétaire.
#[derive(Debug, Clone)]
pub struct EditionCommentaire {
    /// Ligne de la grille dont on édite le commentaire.
    pub ligne: usize,
    /// Champ de saisie du texte, pré-rempli avec la note existante.
    pub input: TextInput,
}

/// Modale de duplication d'année : pourcentage d'ajustement et pas
/// d'arrondi (strictement positif), cible = année affichée + 1.
#[derive(Debug, Clone)]
pub struct EditionDuplication {
    /// Pourcentage d'ajustement (peut être négatif ou nul).
    pub pourcent: TextInput,
    /// Pas d'arrondi, strictement positif.
    pub pas: TextInput,
    /// Champ actif : 0 = pourcentage, 1 = pas.
    pub champ: usize,
    /// Motif du dernier refus de validation.
    pub erreur: Option<String>,
}

impl EditionDuplication {
    #[must_use]
    pub fn nouveau() -> Self {
        let mut pourcent = TextInput::with_value("0");
        pourcent.set_focused(true);
        Self {
            pourcent,
            pas: TextInput::with_value("0.01"),
            champ: 0,
            erreur: None,
        }
    }
}

/// Famille de rollover d'un compte : ses deux premiers segments
/// (`Expenses:Alimentation:Courses` → `Expenses:Alimentation`), la clé des
/// préférences de configuration.
#[must_use]
pub fn famille(compte: &str) -> String {
    let mut segments = compte.split(':');
    let premier = segments.next().unwrap_or("");
    match segments.next() {
        Some(second) => format!("{premier}:{second}"),
        None => premier.to_string(),
    }
}

/// Années proposées par la navigation : celles du ledger (directives) plus
/// l'année civile et la suivante.
fn annees_disponibles(directives: &[DirectiveBudget], annee_civile: i16) -> BTreeSet<i16> {
    let mut annees: BTreeSet<i16> = directives.iter().map(|d| d.date.year()).collect();
    annees.insert(annee_civile);
    annees.insert(annee_civile + 1);
    annees
}

/// Diff présenté avant l'envoi d'une écriture de cellule : la commande est
/// **mémorisée** (jamais envoyée) tant que l'utilisateur n'a pas confirmé.
#[derive(Debug, Clone)]
pub struct ConfirmationDiff {
    /// Écriture à envoyer après confirmation.
    pub action: ActionBudget,
    /// Lignes concernées (`-` ancienne, `+` nouvelle) — calculées par
    /// `rpa-budget`, pas par la vue.
    pub apercu: ApercuCellule,
}

impl UiState {
    pub fn nouveau(annee: i16) -> Self {
        Self {
            annee,
            ligne_selectionne: 0,
            mois_selectionne: 0,
            posting_selectionne: 0,
            edition: None,
            edition_commentaire: None,
            confirmation: None,
            duplication: None,
            defilement: 0,
            visibles: 0,
        }
    }

    /// Nombre de lignes de la grille.
    pub fn nb_lignes(&self, grille: Option<&BudgetGrid>) -> usize {
        grille.map_or(0, |g| g.rows.len())
    }

    /// Index de ligne sélectionné clampé.
    pub fn ligne_index(&self, grille: Option<&BudgetGrid>) -> usize {
        let nb = self.nb_lignes(grille);
        if nb == 0 {
            return 0;
        }
        self.ligne_selectionne.min(nb - 1)
    }

    /// Passe à la ligne suivante, en faisant défiler la fenêtre quand la
    /// sélection en sort (↓ ne sautait pas de ligne au-delà du cadre).
    pub fn ligne_suivante(&mut self, grille: Option<&BudgetGrid>) {
        let nb = self.nb_lignes(grille);
        if nb == 0 {
            return;
        }
        self.ligne_selectionne = (self.ligne_selectionne + 1).min(nb - 1);
        self.borner_defilement_a_selection();
    }

    /// Passe à la ligne précédente.
    pub fn ligne_precedente(&mut self) {
        if self.ligne_selectionne > 0 {
            self.ligne_selectionne -= 1;
        }
        self.borner_defilement_a_selection();
    }

    /// Garde la sélection dans la fenêtre visible (`visibles` mesuré au
    /// rendu ; 0 = terminal minuscule, traité comme 1).
    fn borner_defilement_a_selection(&mut self) {
        let visibles = self.visibles.max(1);
        if self.ligne_selectionne < self.defilement {
            self.defilement = self.ligne_selectionne;
        } else if self.ligne_selectionne >= self.defilement + visibles {
            self.defilement = self.ligne_selectionne + 1 - visibles;
        }
    }

    /// Passe au mois suivant.
    pub fn mois_suivant(&mut self) {
        self.mois_selectionne = (self.mois_selectionne + 1).min(11);
    }

    /// Passe au mois précédent.
    pub fn mois_precedent(&mut self) {
        if self.mois_selectionne > 0 {
            self.mois_selectionne -= 1;
        }
    }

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

/// Style de la croix de sélection (cellule active + en-tête du mois
/// sélectionné) : bleu + blanc + gras, cohérent avec l'éditeur de cellule
/// qui s'ouvre sur cette même cellule. La ligne est marquée à part, en
/// gris discret (voir `afficher`).
fn style_selection() -> Style {
    Style::default()
        .bg(Color::Blue)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD)
}

/// Dessine l'écran budget dans la zone `area`. `commentaires` est la map
/// compte → note de l'année affichée (lue depuis le ledger).
pub fn afficher(
    f: &mut Frame,
    area: Rect,
    grille: Option<&BudgetGrid>,
    etat: &mut UiState,
    commentaires: &BTreeMap<String, String>,
    rollover_actif: &dyn Fn(&str) -> bool,
    zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) -> Option<ActionBudget> {
    let action = afficher_grille(
        f,
        area,
        grille,
        etat,
        commentaires,
        rollover_actif,
        zones_cliquables,
    );
    // Diff en attente : superposé à la grille, il prime à l'écran comme au
    // clavier (Entrée écrit, Échap annule).
    if let Some(confirmation) = &etat.confirmation {
        afficher_confirmation(f, area, confirmation);
    }
    if let Some(duplication) = &etat.duplication {
        afficher_duplication(f, area, duplication, etat.annee + 1);
    }
    action
}

/// Modale de duplication d'année, superposée à la grille.
pub fn afficher_duplication(
    f: &mut Frame,
    area: Rect,
    duplication: &EditionDuplication,
    cible: i16,
) {
    let zone = crate::app::rect_centre(70, 8, area);
    f.render_widget(Clear, zone);
    let focus = |champ: usize| {
        if duplication.champ == champ {
            Style::default().bg(Color::Blue).fg(Color::White)
        } else {
            Style::default()
        }
    };
    let mut lignes = vec![
        Line::from(format!(" Dupliquer les budgets vers {cible} ")),
        Line::from(format!(
            " Pourcentage d'ajustement : {}",
            duplication.pourcent.ligne_avec_curseur()
        ))
        .style(focus(0)),
        Line::from(format!(
            " Pas d'arrondi (> 0) : {}",
            duplication.pas.ligne_avec_curseur()
        ))
        .style(focus(1)),
    ];
    if let Some(erreur) = &duplication.erreur {
        lignes.push(Line::from(format!(" ⚠ {erreur} ")));
    }
    lignes.push(Line::from(
        " Tab : champ · Entrée : générer · Échap : annuler",
    ));

    let modal = Paragraph::new(lignes).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Duplication d'année "),
    );
    f.render_widget(modal, zone);
}

/// Rendu de la grille budgétaire (le diff de confirmation est superposé par
/// [`afficher`]).
fn afficher_grille(
    f: &mut Frame,
    area: Rect,
    grille: Option<&BudgetGrid>,
    etat: &mut UiState,
    commentaires: &BTreeMap<String, String>,
    rollover_actif: &dyn Fn(&str) -> bool,
    zones_cliquables: &mut Vec<(Rect, ActionClique)>,
) -> Option<ActionBudget> {
    // Année sans fichier de budget : état explicite (et non un écran vide),
    // la duplication reste accessible par `g`.
    let Some(grille) = grille else {
        let message = format!(
            " Aucun budget pour {} — g : dupliquer {} · [ ] : changer d'année ",
            etat.annee,
            etat.annee - 1
        );
        let vide = Paragraph::new(message)
            .block(Block::default().borders(Borders::ALL).title(" Budget "))
            .style(Style::default().fg(Color::Yellow));
        f.render_widget(vide, area);
        return None;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // titre avec année
            Constraint::Length(1), // aide
            Constraint::Min(0),    // tableau
            Constraint::Length(1), // bande de commentaire de la ligne active
        ])
        .split(area);

    // 1. Titre (sans bordure : la rangée fait 1 ligne, une bordure masquerait
    // le texte).
    let titre = Paragraph::new(format!(
        " Budget {}  (flèches haut/bas pour naviguer, gauche/droite pour le mois)",
        etat.annee
    ))
    .style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    );
    f.render_widget(titre, chunks[0]);

    // 2. Aide rapide.
    let aide = Paragraph::new(
        " flèches : naviguer · [ ] : année · g : dupliquer · R : rollover · e : éditer · c : commentaire",
    )
    .style(Style::default().fg(Color::Gray));
    f.render_widget(aide, chunks[1]);

    // 3. Tableau budget vs réel — fenêtre glissante (défilement vertical).
    let lignes = &grille.rows;
    if lignes.is_empty() {
        let vide = Paragraph::new("Aucune ligne budgétaire pour cette année.")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Budget — lignes "),
            )
            .style(Style::default().fg(Color::Yellow));
        f.render_widget(vide, chunks[2]);
        return None;
    }

    let nb_total = lignes.len();
    let visibles = chunks[2]
        .height
        .saturating_sub(3) // bordures + en-tête
        .saturating_sub(1) // marge
        as usize;
    etat.visibles = visibles;
    etat.defilement = etat
        .defilement
        .min(nb_total.saturating_sub(visibles.max(1)));

    // Ajuste la sélection si elle sort de la fenêtre visible. Fenêtre plus
    // courte que les en-têtes (`visibles == 0`) : aucune soustraction non
    // bornée, la sélection reste simplement bornée aux lignes existantes.
    let ligne_idx = etat.ligne_index(Some(grille));
    if visibles > 0 {
        if ligne_idx < etat.defilement {
            etat.ligne_selectionne = etat.defilement;
        } else if ligne_idx >= etat.defilement + visibles {
            etat.ligne_selectionne = etat.defilement + visibles - 1;
        }
    }

    // Deux lignes de même compte mais de devises différentes : la devise est
    // affichée pour les distinguer.
    let mut occurrences: BTreeMap<&str, usize> = BTreeMap::new();
    for ligne in lignes {
        *occurrences.entry(ligne.account.as_str()).or_default() += 1;
    }
    let comptes_multiples: BTreeSet<&str> = occurrences
        .iter()
        .filter(|(_, nombre)| **nombre > 1)
        .map(|(compte, _)| *compte)
        .collect();
    let ligne_idx = etat.ligne_index(Some(grille));
    let mois_idx = etat.mois_selectionne;
    let edition = etat.edition.as_ref();

    // En-têtes de colonnes : Poste | Jan | Fév | ... | Déc | Total | Écart.
    // Croix de sélection : l'en-tête du mois sélectionné porte le même
    // marqueur bleu que la cellule — la colonne se repère d'un coup d'œil
    // depuis le haut du tableau, même quand la ligne est loin.
    let mois_noms = [
        "Jan", "Fév", "Mar", "Avr", "Mai", "Juin", "Juil", "Aoû", "Sep", "Oct", "Nov", "Déc",
    ];
    let header_cells: Vec<Cell> = std::iter::once(Cell::from("Poste"))
        .chain(mois_noms.iter().enumerate().map(|(m, nom)| {
            if m == mois_idx {
                Cell::from(*nom).style(style_selection())
            } else {
                Cell::from(*nom)
            }
        }))
        .chain([Cell::from("Total"), Cell::from("Écart")])
        .collect();

    let rows: Vec<Row> = lignes
        .iter()
        .enumerate()
        .skip(etat.defilement)
        .take(visibles)
        .map(|(i, ligne)| {
            let selected = i == ligne_idx;
            let style = if selected {
                // Croix de sélection : ligne en gris discret — le REVERSED
                // intégral écrasait le rouge de l'écart et ne disait rien
                // du mois. La cellule active (ci-dessous) porte le marqueur
                // fort ; `Cell::render` applique son style APRÈS celui de
                // la rangée (ratatui 0.26.3) : les champs `None` héritent
                // du fond gris, le bleu de la cellule l'écrase.
                Style::default().bg(Color::DarkGray)
            } else {
                Style::default()
            };
            let mut libelle = if comptes_multiples.contains(ligne.account.as_str()) {
                format!("{} ({})", ligne.account, ligne.currency)
            } else {
                ligne.account.clone()
            };
            // Marque de rollover : la préférence est portée par la famille.
            if rollover_actif(&famille(&ligne.account)) {
                libelle = format!("↻ {libelle}");
            }
            let mut cells: Vec<Cell> = vec![Cell::from(libelle)];
            let mut total_budget = Decimal::ZERO;
            let mut total_reel = Decimal::ZERO;
            for (m, cell) in ligne.cells.iter().enumerate() {
                total_budget += cell.budgeted;
                total_reel += cell.actual;
                if let Some(e) = edition.filter(|e| e.ligne == i && e.mois == m) {
                    // Cellule en cours d'édition : la saisie remplace la
                    // valeur, avec caret ; rouge si le montant n'est pas
                    // un Decimal valide (l'édition reste alors ouverte).
                    let valide = e
                        .input
                        .value
                        .trim()
                        .replace(',', ".")
                        .parse::<Decimal>()
                        .is_ok();
                    let style_cellule = Style::default()
                        .bg(Color::Blue)
                        .fg(if valide { Color::White } else { Color::Red })
                        .add_modifier(Modifier::BOLD);
                    cells.push(Cell::from(e.input.ligne_avec_curseur()).style(style_cellule));
                } else if selected && m == mois_idx {
                    // Cellule active de la croix de sélection (hors édition :
                    // la cellule éditée porte déjà son propre style bleu).
                    cells.push(
                        Cell::from(format!("{:>6}", nombre(cell.budgeted)))
                            .style(style_selection()),
                    );
                } else {
                    cells.push(Cell::from(format!("{:>6}", nombre(cell.budgeted))));
                }
            }
            let ecart = total_budget - total_reel;
            cells.push(Cell::from(format!("{:>10}", eur(total_budget))));
            let style_ecart = if ecart < Decimal::ZERO {
                // Dépassement : le réel a mangé le budget.
                Style::default().fg(Color::Red)
            } else {
                Style::default()
            };
            cells.push(Cell::from(format!("{:>10}", eur(ecart))).style(style_ecart));
            Row::new(cells).style(style)
        })
        .collect();

    // Largeurs proportionnelles : la grille tiendait ≈183 colonnes en
    // largeurs fixes — Total/Écart étaient hors écran dès 120 colonnes.
    // Les cellules mensuelles sont compactes (nombre sans €) : sur un
    // terminal étroit, le clip droit perd d'abord les décimales — dégradation
    // lisible (« 1 234 » reste affiché).
    let widths: Vec<Constraint> = std::iter::once(Constraint::Percentage(20))
        .chain(std::iter::repeat_n(Constraint::Percentage(5), 12))
        .chain([Constraint::Percentage(10), Constraint::Percentage(10)])
        .collect();

    let titre = if let Some(e) = edition {
        let compte = grille
            .rows
            .get(e.ligne)
            .map_or_else(|| "?".to_string(), |l| l.account.clone());
        if e.avertissement_mixte {
            format!(
                " Édition — {} {} · ⚠ une directive prend effet en cours de mois : la saisie ne couvre que le début du mois — Entrée à nouveau pour confirmer, Esc pour annuler ",
                mois_noms[e.mois], compte
            )
        } else {
            format!(
                " Édition — {} {} (Entrée : valider, Esc : annuler) ",
                mois_noms[e.mois], compte
            )
        }
    } else {
        // Position complète dans le titre : lisible même si les couleurs
        // passent mal sur le terminal de l'utilisateur.
        let compte = grille
            .rows
            .get(ligne_idx)
            .map_or_else(|| "?".to_string(), |l| l.account.clone());
        let mut titre = format!(
            " Budget vs réel — ligne {}/{} · {} · {} ",
            ligne_idx + 1,
            grille.rows.len(),
            mois_noms[mois_idx],
            compte
        );
        // Indicateur de défilement dans le titre quand des lignes sont cachées.
        if nb_total > visibles {
            titre = format!(
                " Budget vs réel — ligne {}/{} · {} · {} · lignes {}/{} ",
                ligne_idx + 1,
                grille.rows.len(),
                mois_noms[mois_idx],
                compte,
                etat.defilement + 1,
                nb_total
            );
        }
        titre
    };
    let tableau = Table::new(rows, widths)
        .header(
            Row::new(header_cells)
                .style(Style::default().add_modifier(Modifier::BOLD))
                .bottom_margin(1),
        )
        .block(Block::default().borders(Borders::ALL).title(titre))
        .column_spacing(1);

    f.render_widget(tableau, chunks[2]);

    // Enregistrer les zones cliquables des lignes budgétaires : un clic
    // sélectionne la ligne (affichage), sans écriture dans le ledger. La
    // première rangée de données est 3 lignes sous le haut du bloc :
    // bordure, en-tête, marge basse d'en-tête. On ne prend que les lignes
    // visibles dans la fenêtre de défilement.
    for (i, _ligne) in lignes
        .iter()
        .enumerate()
        .skip(etat.defilement)
        .take(visibles)
    {
        let ligne_y = chunks[2].top() + 3 + (i - etat.defilement) as u16;
        if ligne_y >= chunks[2].bottom() {
            break;
        }
        zones_cliquables.push((
            Rect::new(
                chunks[2].left() + 1,
                ligne_y,
                chunks[2].width.saturating_sub(2),
                1,
            ),
            ActionClique::BudgetLigne(i),
        ));
    }

    // Bande de commentaire de la ligne sélectionnée, sous la grille : la
    // note telle qu'elle vit dans le ledger (lignes `;`), ou le prompt de
    // saisie pendant l'édition. Une seule ligne : rien ne bouge dans la
    // grille elle-même (largeurs préservées).
    let ligne_active = grille.rows.get(ligne_idx);
    if let Some(ed) = etat.edition_commentaire.as_ref() {
        // Saisie en cours : le champ prend la bande, avec caret, en bleu.
        let bande = Paragraph::new(format!(
            " 💬 {}  (Entrée : valider, Esc : annuler) ",
            ed.input.ligne_avec_curseur()
        ))
        .style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );
        f.render_widget(bande, chunks[3]);
    } else {
        let note = ligne_active.and_then(|l| commentaires.get(l.account.as_str()));
        let texte = match note {
            Some(n) => format!(" 💬 «{n}»  (c : éditer) "),
            None => " 💬 aucun commentaire  (c : en ajouter) ".to_string(),
        };
        // Disponible du rollover pour le poste sélectionné, quand sa famille
        // est active (calcul pur, aucune écriture).
        let texte = ligne_active.map_or(texte.clone(), |ligne| {
            if !rollover_actif(&famille(&ligne.account)) {
                return texte;
            }
            let arbre = crate::budget::arbre(&grille.rows);
            arbre
                .iter()
                .find(|n| n.compte == ligne.account)
                .map_or(texte.clone(), |noeud| {
                    format!(
                        " ↻ disponible {} : {}  · {texte}",
                        mois_noms[mois_idx],
                        eur(crate::budget::disponible(noeud, mois_idx))
                    )
                })
        });
        let bande = Paragraph::new(texte).style(Style::default().fg(Color::Gray));
        f.render_widget(bande, chunks[3]);
    }

    None
}

/// Modale du diff de confirmation, superposée à la grille (`Clear` + zone
/// centrée, même grammaire visuelle que la modale de suppression).
pub fn afficher_confirmation(f: &mut Frame, area: Rect, confirmation: &ConfirmationDiff) {
    let diff = confirmation.apercu.lignes();
    let hauteur = u16::try_from(diff.len()).unwrap_or(0) + 4;
    let zone = crate::app::rect_centre(78, hauteur, area);
    f.render_widget(Clear, zone);

    let mut texte = vec![Line::from(format!(" {}", confirmation.apercu.resume()))];
    texte.extend(
        diff.into_iter()
            .map(|ligne| Line::from(format!(" {ligne}"))),
    );
    texte.push(Line::from(" Entrée : écrire — Échap : annuler"));

    let style = Style::default().fg(Color::White).bg(Color::Red);
    let modal = Paragraph::new(texte)
        .style(style)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Confirmer l'écriture du budget ")
                .style(style),
        );
    f.render_widget(modal, zone);
}

/// Gère un événement clavier pour le budget. `commentaires` est la map
/// compte → note de l'année affichée (pré-remplissage de l'éditeur).
/// `annee_civile` borne la navigation d'année (années budgétées ∪ {civile, civile + 1}).
pub fn on_key(
    key: KeyEvent,
    etat: &mut UiState,
    grille: Option<&BudgetGrid>,
    directives: &[DirectiveBudget],
    commentaires: &BTreeMap<String, String>,
    annee_civile: i16,
) -> Option<ActionBudget> {
    use crossterm::event::KeyCode;

    // Modale de duplication ouverte : toutes les touches y vont. Entrée
    // valide pourcentage et pas (Decimal), Échap ferme sans commande.
    if etat.duplication.is_some() {
        if key.code == KeyCode::Esc {
            etat.duplication = None;
            return None;
        }
        if key.code == KeyCode::Tab {
            if let Some(duplication) = etat.duplication.as_mut() {
                duplication.champ = 1 - duplication.champ;
            }
            return None;
        }
        if key.code == KeyCode::Enter {
            let mut duplication = etat.duplication.take()?;
            let pourcent = duplication
                .pourcent
                .value
                .trim()
                .replace(',', ".")
                .parse::<Decimal>();
            let pas = duplication
                .pas
                .value
                .trim()
                .replace(',', ".")
                .parse::<Decimal>();
            match (pourcent, pas) {
                (Ok(pourcent), Ok(pas)) if pas > Decimal::ZERO => {
                    let source = etat.annee;
                    let cible = source + 1;
                    // Refus avant écriture : une directive budgétaire de
                    // l'année cible interdit la duplication (le writer
                    // refuserait aussi, mais l'utilisateur doit le savoir
                    // dans la modale sans attendre l'aller-retour).
                    if directives
                        .iter()
                        .any(|d| d.date.to_string().starts_with(&format!("{cible}-")))
                    {
                        duplication.erreur =
                            Some(format!("l'année {cible} contient déjà des budgets"));
                    } else {
                        return Some(ActionBudget::GenererAnnee {
                            source,
                            cible,
                            pourcent,
                            pas,
                        });
                    }
                }
                (_, Ok(_)) => {
                    duplication.erreur =
                        Some("le pas d'arrondi doit être strictement positif".to_string());
                }
                _ => {
                    duplication.erreur =
                        Some("pourcentage et pas doivent être des nombres valides".to_string());
                }
            }
            etat.duplication = Some(duplication);
            return None;
        }
        if let Some(duplication) = etat.duplication.as_mut() {
            if duplication.champ == 0 {
                duplication.pourcent.on_key(key);
            } else {
                duplication.pas.on_key(key);
            }
        }
        return None;
    }

    // Diff de confirmation ouvert : il prime sur tout le reste de l'écran.
    // Entrée envoie l'écriture mémorisée, Échap l'abandonne ; les autres
    // touches sont consommées sans effet (ni navigation, ni commande globale).
    if etat.confirmation.is_some() {
        return match key.code {
            KeyCode::Enter => etat
                .confirmation
                .take()
                .map(|confirmation| confirmation.action),
            KeyCode::Esc => {
                etat.confirmation = None;
                None
            }
            _ => None,
        };
    }

    // Édition du commentaire ouverte : toutes les touches y vont (le texte
    // peut contenir r, l, e, x…). Entrée valide (texte nettoyé, vide =
    // suppression), Esc annule sans écriture.
    if let Some(ed) = &mut etat.edition_commentaire {
        if ed.input.on_key(key) {
            return None;
        }
        return match key.code {
            KeyCode::Enter => {
                let Some(grille) = grille else {
                    etat.edition_commentaire = None;
                    return None;
                };
                let Some(ligne) = grille.rows.get(ed.ligne) else {
                    etat.edition_commentaire = None;
                    return None;
                };
                let action = ActionBudget::Commentaire {
                    annee: etat.annee,
                    compte: ligne.account.clone(),
                    texte: rpa_budget::nettoie(&ed.input.value),
                };
                etat.edition_commentaire = None;
                Some(action)
            }
            KeyCode::Esc => {
                etat.edition_commentaire = None;
                None
            }
            _ => None,
        };
    }

    // Édition en cours : toutes les touches y vont (un montant peut
    // contenir r, l, x…). Entrée valide, Esc annule sans écriture ; un
    // montant invalide garde l'édition ouverte (la cellule est rendue en
    // rouge). Tant que l'édition n'est pas validée, AUCUNE écriture n'a
    // lieu — c'est la régression du comportement « 'e' réécrivait la
    // cellule avec sa valeur existante ».
    if let Some(edition) = &mut etat.edition {
        if edition.input.on_key(key) {
            return None;
        }
        return match key.code {
            KeyCode::Enter => {
                let Some(grille) = grille else {
                    etat.edition = None;
                    return None;
                };
                let Some(ligne) = grille.rows.get(edition.ligne) else {
                    etat.edition = None;
                    return None;
                };
                // Virgule décimale acceptée (saisie française) ; le parse
                // est un `Decimal` de bout en bout, jamais de f64.
                let texte = edition.input.value.trim().replace(',', ".");
                let Ok(montant) = texte.parse::<Decimal>() else {
                    return None;
                };
                let Some(date) =
                    NaiveDate::new(etat.annee, i8::try_from(edition.mois + 1).unwrap_or(1), 1).ok()
                else {
                    etat.edition = None;
                    return None;
                };
                // Mois mixte : une directive prend effet après le 1er. La
                // saisie ne couvre que le début du mois — avertir et
                // demander une confirmation explicite avant d'écrire.
                if grille.mois_mixte(&ligne.account, &ligne.currency, edition.mois)
                    && !edition.avertissement_mixte
                {
                    edition.avertissement_mixte = true;
                    return None;
                }
                let action = ActionBudget::Cellule {
                    annee: etat.annee,
                    date,
                    compte: ligne.account.clone(),
                    devise: ligne.currency.clone(),
                    montant,
                };
                etat.edition = None;
                // Diff de confirmation : l'écriture est montrée avant d'être
                // envoyée. Un montant déjà en vigueur n'écrit rien du tout
                // (le fichier reste identique à l'octet).
                let apercu = rpa_budget::apercu_cellule(
                    date,
                    &ligne.account,
                    &ligne.currency,
                    montant,
                    directives,
                );
                if apercu == ApercuCellule::Inchange {
                    return None;
                }
                etat.confirmation = Some(ConfirmationDiff { action, apercu });
                None
            }
            KeyCode::Esc => {
                etat.edition = None;
                None
            }
            _ => None,
        };
    }

    match key.code {
        KeyCode::Up => {
            etat.ligne_precedente();
            None
        }
        KeyCode::Down => {
            etat.ligne_suivante(grille);
            None
        }
        KeyCode::PageUp => {
            let nb_total = grille.map_or(0, |g| g.rows.len());
            let delta = -(etat.visibles.max(1) as isize);
            etat.defiler(nb_total, delta);
            // Ajuste la sélection pour qu'elle reste dans la fenêtre visible.
            if etat.ligne_selectionne < etat.defilement {
                etat.ligne_selectionne = etat.defilement;
            }
            None
        }
        KeyCode::PageDown => {
            let nb_total = grille.map_or(0, |g| g.rows.len());
            let delta = etat.visibles.max(1) as isize;
            etat.defiler(nb_total, delta);
            if etat.ligne_selectionne >= etat.defilement + etat.visibles {
                etat.ligne_selectionne = (etat.defilement + etat.visibles)
                    .min(nb_total)
                    .saturating_sub(1);
            }
            None
        }
        KeyCode::Left => {
            etat.mois_precedent();
            None
        }
        KeyCode::Right => {
            etat.mois_suivant();
            None
        }
        KeyCode::Char('c') => {
            // Ouvre l'éditeur de commentaire sur la ligne sélectionnée,
            // pré-rempli avec la note existante (lecture depuis le ledger).
            // Aucune écriture à ce stade : la commande ne part qu'à la
            // validation (Entrée).
            let grille = grille?;
            if grille.rows.is_empty() {
                return None;
            }
            let ligne_idx = etat.ligne_index(Some(grille));
            let compte = &grille.rows[ligne_idx].account;
            let mut input =
                TextInput::with_value(commentaires.get(compte).cloned().unwrap_or_default());
            input.set_focused(true);
            etat.edition_commentaire = Some(EditionCommentaire {
                ligne: ligne_idx,
                input,
            });
            None
        }
        KeyCode::Char('e') => {
            // Ouvre l'éditeur sur la cellule sélectionnée, pré-rempli avec
            // la valeur courante. Aucune écriture à ce stade : la commande
            // ne part qu'à la validation (Entrée).
            let grille = grille?;
            if grille.rows.is_empty() {
                return None;
            }
            let ligne_idx = etat.ligne_index(Some(grille));
            let mois = etat.mois_selectionne;
            let ligne = &grille.rows[ligne_idx];
            // Part propre brute : pour un parent, l'agrégat affiché inclut ses
            // sous-postes et ne doit jamais être réécrit sur sa directive.
            let valeur = grille.montant_propre(&ligne.account, &ligne.currency, mois);
            let mut input = TextInput::with_value(valeur.to_string());
            input.set_focused(true);
            etat.edition = Some(EditionCellule {
                ligne: ligne_idx,
                mois,
                input,
                avertissement_mixte: false,
            });
            None
        }
        KeyCode::Char('g') => {
            // Duplication vers l'année suivante : paramètres saisis dans une
            // modale, pré-vérification faite par le worker/writer.
            etat.duplication = Some(EditionDuplication::nouveau());
            None
        }
        KeyCode::Char('R') => {
            let grille = grille?;
            let ligne = grille.rows.get(etat.ligne_index(Some(grille)))?;
            Some(ActionBudget::BasculerRollover(famille(&ligne.account)))
        }
        KeyCode::Char('[') => {
            let annees = annees_disponibles(directives, annee_civile);
            if let Some(precedente) = annees.range(..etat.annee).next_back().copied() {
                etat.annee = precedente;
                etat.defilement = 0;
                etat.ligne_selectionne = 0;
            }
            None
        }
        KeyCode::Char(']') => {
            let annees = annees_disponibles(directives, annee_civile);
            if let Some(suivante) = annees.range(etat.annee + 1..).next().copied() {
                etat.annee = suivante;
                etat.defilement = 0;
                etat.ligne_selectionne = 0;
            }
            None
        }
        _ => None,
    }
}

/// Liste des raccourcis clavier de l'onglet Budget.
pub fn raccourcis() -> Vec<crate::views::aide::Raccourci> {
    use crate::views::aide::{Categorie, Raccourci};
    vec![
        Raccourci::new("↑ / ↓", "Déplacer la sélection", Categorie::Navigation),
        Raccourci::new("Molette", "Défiler", Categorie::Navigation),
        Raccourci::new("e", "Éditer la cellule", Categorie::Actions),
        Raccourci::new("c", "Éditer le commentaire", Categorie::Actions),
        Raccourci::new("g", "Générer une année", Categorie::Actions),
        Raccourci::new("[ / ]", "Changer d'année", Categorie::Navigation),
        Raccourci::new("R", "Basculer le rollover", Categorie::Actions),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_hors_fenetre_fait_defiler() {
        let mut etat = UiState::nouveau(2026);
        etat.visibles = 3;
        etat.defilement = 0;
        etat.ligne_selectionne = 3;
        etat.borner_defilement_a_selection();
        assert_eq!(etat.defilement, 1, "↓ au-delà du cadre fait défiler");

        etat.ligne_selectionne = 1;
        etat.borner_defilement_a_selection();
        assert_eq!(etat.defilement, 1, "↑ dans la fenêtre ne défile pas");

        etat.ligne_selectionne = 0;
        etat.borner_defilement_a_selection();
        assert_eq!(etat.defilement, 0, "↑ au-dessus du cadre remonte");

        etat.visibles = 0; // terminal minuscule : pas de division par zéro
        etat.ligne_selectionne = 2;
        etat.borner_defilement_a_selection();
        assert_eq!(etat.defilement, 2);
    }
}
