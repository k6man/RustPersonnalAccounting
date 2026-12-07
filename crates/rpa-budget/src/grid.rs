//! Grille budgétaire **postes × 12 mois** (module pur, aucun I/O).
//!
//! Construite sur [`rustledger_budget`] : chaque cellule vient d'un appel
//! mensuel à [`Budgets::compare`] (fenêtre `[1er, 1er du mois suivant)`),
//! avec `children = true` — un poste parent agrège ses sous-postes
//! (addition, pas absorption : chaque poste garde sa propre ligne).
//!
//! Sémantique héritée du modèle Fava/rustledger :
//! - budget mensualisé = accrual de la fenêtre (pro-rata par jour pour les
//!   directives datées en milieu de mois, dénominateur = durée calendaire) ;
//! - réel = écritures de la fenêtre, sign-normalisées, comptées à partir du
//!   début d'effet du budget (rien avant) ;
//! - un poste sans directive en force sur un mois → cellule à zéro.

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;
use rustledger_budget::{Bucket, Budgets};
use rustledger_core::{Account, AccountTypes, Directive, NaiveDate};

/// Une cellule (mois) d'un poste : budget mensuel effectif et réel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GridCell {
    pub budgeted: Decimal,
    pub actual: Decimal,
}

impl GridCell {
    /// Écart budget − réel (positif : sous le budget).
    #[must_use]
    pub fn remaining(&self) -> Decimal {
        self.budgeted - self.actual
    }

    /// Fraction consommée (0..1) ; `None` si budget nul (division évitée).
    #[must_use]
    pub fn used_fraction(&self) -> Option<f64> {
        if self.budgeted.is_zero() {
            None
        } else {
            Some(f64::try_from(self.actual / self.budgeted).unwrap_or(f64::INFINITY))
        }
    }
}

/// Une ligne de la grille : un poste (compte budgété, devise) × 12 mois.
#[derive(Debug, Clone)]
pub struct GridRow {
    pub account: String,
    pub currency: String,
    /// Cellules janvier → décembre (index = mois − 1).
    pub cells: [GridCell; 12],
}

impl GridRow {
    /// Budget cumulé sur l'année.
    #[must_use]
    pub fn budgeted_year(&self) -> Decimal {
        self.cells.iter().map(|c| c.budgeted).sum()
    }

    /// Réel cumulé sur l'année.
    #[must_use]
    pub fn actual_year(&self) -> Decimal {
        self.cells.iter().map(|c| c.actual).sum()
    }

    /// Écart annuel (budget − réel).
    #[must_use]
    pub fn remaining_year(&self) -> Decimal {
        self.budgeted_year() - self.actual_year()
    }
}

/// Totaux d'un mois, par catégorie de comptes (chaque budget ET chaque
/// écriture comptés exactement une fois — jamais la somme des lignes,
/// qui double-compte les enfants sous leurs parents).
#[derive(Debug, Clone)]
pub struct ColumnTotal {
    /// Libellé de la catégorie (nom de type de compte).
    pub bucket: String,
    pub currency: String,
    pub budgeted: Decimal,
    pub actual: Decimal,
}

/// La grille complète d'une année.
#[derive(Debug, Clone)]
pub struct BudgetGrid {
    pub year: i16,
    /// Lignes triées par (compte, devise).
    pub rows: Vec<GridRow>,
    /// Totaux par mois (12 vecteurs, un par mois, triés comme `compare`).
    pub totals: Vec<Vec<ColumnTotal>>,
    /// Diagnostics du modèle (directives illisibles, comptes non ouverts…),
    /// dédupliqués sur l'année et triés.
    pub warnings: Vec<String>,
    /// Montant **brut** (non proratisé) de la directive de budget propre à la
    /// ligne, en vigueur au 1er de chaque mois. Pour un parent, c'est sa
    /// **part propre** — l'agrégat affiché (`GridCell::budgeted`) inclut ses
    /// sous-postes. Sert au préremplissage de l'éditeur, jamais à l'affichage
    /// des cellules.
    propres: Propres,
    /// Mois où une directive du compte prend effet **après** le 1er : la
    /// valeur affichée est proratisée et l'édition au 1er ne couvre qu'une
    /// partie du mois (« mois mixte »).
    mixtes: Mixtes,
}

impl BudgetGrid {
    /// Construit la grille d'une année à partir des directives du ledger
    /// (toutes — le modèle filtre lui-même les `custom "budget"`).
    #[must_use]
    pub fn build(directives: &[Directive], types: &AccountTypes, year: i16) -> Self {
        let budgets = Budgets::from_directives(directives);

        let mut cells: BTreeMap<(String, String), [GridCell; 12]> = BTreeMap::new();
        let mut totals: Vec<Vec<ColumnTotal>> = vec![Vec::new(); 12];
        let mut warnings: BTreeSet<String> = BTreeSet::new();

        for month in 1..=12u8 {
            // Année que le calendrier ne représente pas : aucun mois à
            // construire, jamais de panic (spec Calendrier sûr).
            let (Some(from), Some(to)) =
                (month_start(year, month), month_start_exclusive(year, month))
            else {
                continue;
            };
            let comparison = budgets.compare(directives, types, from, to, true, None);

            for row in &comparison.rows {
                let key = (
                    row.account.as_str().to_string(),
                    row.currency.as_str().to_string(),
                );
                let row_cells = cells
                    .entry(key)
                    .or_insert_with(|| [GridCell::default(); 12]);
                row_cells[usize::from(month) - 1] = GridCell {
                    budgeted: row.budgeted.unwrap_or_default(),
                    actual: row.actual.unwrap_or_default(),
                };
            }
            for total in &comparison.totals {
                totals[usize::from(month) - 1].push(ColumnTotal {
                    bucket: bucket_label(&total.bucket, types),
                    currency: total.currency.as_str().to_string(),
                    budgeted: total.budgeted.unwrap_or_default(),
                    actual: total.actual.unwrap_or_default(),
                });
            }
            for error in &comparison.errors {
                warnings.insert(format!(
                    "{} {} : {}",
                    error.date,
                    error.account.as_ref().map_or("?", Account::as_str),
                    error.reason
                ));
            }
        }

        let (propres, mixtes) = montants_propres(&budgets, year);

        Self {
            year,
            rows: cells
                .into_iter()
                .map(|((account, currency), row_cells)| GridRow {
                    account,
                    currency,
                    cells: row_cells,
                })
                .collect(),
            totals,
            warnings: warnings.into_iter().collect(),
            propres,
            mixtes,
        }
    }

    /// La ligne d'un poste (par nom exact), s'il est budgété.
    #[must_use]
    pub fn row(&self, account: &str) -> Option<&GridRow> {
        self.rows.iter().find(|r| r.account == account)
    }

    /// Grille construite à partir de lignes déjà calculées (aucune directive
    /// sous la main) : totaux et avertissements vides, part propre = cellule
    /// affichée. Sert aux aperçus et aux tests, jamais au ledger réel.
    #[must_use]
    pub fn avec_lignes(year: i16, rows: Vec<GridRow>) -> Self {
        let mut propres = BTreeMap::new();
        for row in &rows {
            propres.insert(
                (row.account.clone(), row.currency.clone()),
                row.cells.map(|cellule| cellule.budgeted),
            );
        }
        Self {
            year,
            rows,
            totals: Vec::new(),
            warnings: Vec::new(),
            propres,
            mixtes: BTreeSet::new(),
        }
    }

    /// Part **propre** d'un poste au mois `mois_zero` : montant brut de sa
    /// directive en vigueur au 1er, hors agrégation des sous-postes et hors
    /// proratisation (`0` s'il n'a aucune directive propre). C'est la valeur
    /// que l'éditeur doit préremplir pour un parent, jamais l'agrégat.
    #[must_use]
    pub fn montant_propre(&self, account: &str, currency: &str, mois_zero: usize) -> Decimal {
        self.propres
            .get(&(account.to_string(), currency.to_string()))
            .and_then(|mois| mois.get(mois_zero.min(11)).copied())
            .unwrap_or_default()
    }

    /// Le mois (`mois_zero`) voit-il une directive du compte prendre effet
    /// **après** le 1er ? La cellule affichée est alors proratisée et une
    /// édition au 1er ne couvre que le début du mois.
    #[must_use]
    pub fn mois_mixte(&self, account: &str, currency: &str, mois_zero: usize) -> bool {
        self.mixtes
            .contains(&(account.to_string(), currency.to_string(), mois_zero.min(11)))
    }
}

/// Montants bruts par (compte, devise) × 12.
type Propres = BTreeMap<(String, String), [Decimal; 12]>;
/// Mois mixtes : (compte, devise, index de mois 0-based).
type Mixtes = BTreeSet<(String, String, usize)>;

/// Montants bruts par (compte, devise) × 12 et mois mixtes, d'après les
/// directives de budget (une directive `monthly` reste en vigueur jusqu'à la
/// suivante).
fn montants_propres(budgets: &Budgets, year: i16) -> (Propres, Mixtes) {
    let mut par_cle: BTreeMap<(String, String), Vec<(NaiveDate, Decimal)>> = BTreeMap::new();
    for entry in budgets.entries() {
        par_cle
            .entry((
                entry.account.as_str().to_string(),
                entry.currency.as_str().to_string(),
            ))
            .or_default()
            .push((entry.from, entry.amount));
    }

    let mut propres: Propres = BTreeMap::new();
    let mut mixtes: Mixtes = BTreeSet::new();
    for (cle, mut entrees) in par_cle {
        entrees.sort_by_key(|(date, _)| *date);
        let mut mois_valeurs = [Decimal::ZERO; 12];
        for month in 1..=12u8 {
            let (Some(debut), Some(fin)) =
                (month_start(year, month), month_start_exclusive(year, month))
            else {
                continue;
            };
            let index = usize::from(month) - 1;
            if let Some((_, montant)) = entrees.iter().rev().find(|(date, _)| *date <= debut) {
                mois_valeurs[index] = *montant;
            }
            if entrees.iter().any(|(date, _)| *date > debut && *date < fin) {
                mixtes.insert((cle.0.clone(), cle.1.clone(), index));
            }
        }
        propres.insert(cle, mois_valeurs);
    }
    (propres, mixtes)
}

/// Nom canonique de la catégorie (vocabulaire filaire de rustledger :
/// `assets`, `expenses`… ou racine personnalisée).
fn bucket_label(bucket: &Bucket, _types: &AccountTypes) -> String {
    match bucket {
        Bucket::Typed(kind) => kind.as_str().to_string(),
        Bucket::Other(root) => root.as_str().to_string(),
    }
}

/// 1er jour du mois (`year`, `month`).
/// Retourne `None` si la date est invalide (mois hors 1..=12, année hors limites).
#[must_use]
pub fn month_start(year: i16, month: u8) -> Option<NaiveDate> {
    NaiveDate::new(year, i8::try_from(month).ok()?, 1).ok()
}

/// 1er jour du mois **suivant** (borne exclusive de la fenêtre).
/// Retourne `None` si la date est invalide (pas d'année fausse silencieuse à i16::MAX).
#[must_use]
pub fn month_start_exclusive(year: i16, month: u8) -> Option<NaiveDate> {
    if month == 12 {
        NaiveDate::new(year.checked_add(1)?, 1, 1).ok()
    } else if month == 0 {
        // Le mois 0 n'existe pas ; sans cette borne il renvoyait le 1er
        // janvier (revue 0.2.2, M17).
        None
    } else {
        NaiveDate::new(year, i8::try_from(month).ok()? + 1, 1).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn types() -> AccountTypes {
        AccountTypes {
            assets: "Assets".to_string(),
            liabilities: "Liabilities".to_string(),
            equity: "Equity".to_string(),
            income: "Income".to_string(),
            expenses: "Expenses".to_string(),
        }
    }

    #[test]
    fn annee_hors_bornes_ne_panique_pas() {
        // spec: piloter-budget/Calendrier sûr/Année hors bornes
        let grille = BudgetGrid::build(&[], &types(), 9999);
        assert!(grille.rows.is_empty());
    }

    #[test]
    // spec: piloter-budget/Calendrier sûr/Mois invalide
    fn mois_hors_1_a_12_retourne_none() {
        assert!(month_start(2026, 0).is_none(), "mois 0");
        assert!(month_start(2026, 13).is_none(), "mois 13");
        assert_eq!(
            month_start(2026, 2),
            Some(NaiveDate::new(2026, 2, 1).expect("février"))
        );
    }

    #[test]
    fn mois_zero_n_a_pas_de_borne_suivante() {
        assert!(month_start_exclusive(2026, 0).is_none());
        assert!(month_start_exclusive(2026, 13).is_none());
        assert_eq!(
            month_start_exclusive(2026, 12),
            Some(NaiveDate::new(2027, 1, 1).expect("janvier"))
        );
    }
}
