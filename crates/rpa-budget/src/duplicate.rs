//! Duplication d'année budgétaire N → N+1 (module pur).
//!
//! Recopie les budgets **en vigueur pendant l'année source** vers l'année
//! cible (la supersession étant datée, la recopie est une opération d'édition
//! — cf. docs/ADR-005, décision 4) :
//! - la directive en vigueur au 1er janvier (datée d'une année antérieure,
//!   donc héritée) est matérialisée au 1er janvier de l'année cible ;
//! - les directives datées de l'année source sont recopiées au même jour de
//!   l'année cible ;
//! - ajustement optionnel en pour cent (peut être négatif) ;
//! - arrondi **au multiple supérieur** d'un pas « rond » paramétrable
//!   (`0.01` = centimes exacts, `1.00` = euros entiers, `5.00` = multiple
//!   de 5 €…) ;
//! - sortie = liste de directives canoniques triées par (date, compte),
//!   prête pour le writer.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use thiserror::Error;

use rustledger_budget::{Budgets, Interval};
use rustledger_core::{Amount, Directive, MetaValue, NaiveDate};

/// Directives d'un (compte, devise), triées par date : (date, montant, intervalle).
type EntreesBudget = Vec<(NaiveDate, Decimal, Interval)>;

/// Erreurs de duplication.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum DuplicationError {
    /// Le pas d'arrondi doit être strictement positif.
    #[error("pas d'arrondi invalide : {0} (attendu > 0)")]
    InvalidStep(String),
    /// Aucune directive de budget pour l'année source.
    #[error("aucun budget trouvé pour {0}")]
    EmptySourceYear(i16),
    /// L'année cible est déjà budgétée (écrasement silencieux refusé) ou le
    /// décalage de date est impossible (bornes du calendrier atteintes).
    #[error("{0}")]
    Conflict(String),
}

/// Duplique les budgets en vigueur pendant `source_year` vers `target_year`.
///
/// `percent` est un pour cent (`6` = +6 %, `-10` = −10 %, `0` = copie exacte,
/// opération idempotente). `step` est le pas d'arrondi supérieur en unités de
/// devise (voir le module). L'année cible ne doit contenir **aucune** directive
/// de budget (sinon duplication en double — refusé).
pub fn duplicate_year(
    directives: &[Directive],
    source_year: i16,
    target_year: i16,
    percent: Decimal,
    step: Decimal,
) -> Result<Vec<Directive>, DuplicationError> {
    if step <= Decimal::ZERO {
        return Err(DuplicationError::InvalidStep(step.to_string()));
    }
    if target_year == source_year {
        return Err(DuplicationError::Conflict(format!(
            "année cible identique à la source ({source_year})"
        )));
    }

    let budgets = Budgets::from_directives(directives);

    // Garde : toute directive budgétaire datée de l'année cible interdit la
    // duplication (pas d'écrasement ni de doublon silencieux).
    if let Some(entry) = budgets
        .entries()
        .find(|entry| entry.from.year() == target_year)
    {
        return Err(DuplicationError::Conflict(format!(
            "budget {} ({}) déjà présent pour {target_year}",
            entry.account.as_str(),
            entry.currency.as_str()
        )));
    }

    let debut = NaiveDate::new(source_year, 1, 1)
        .map_err(|_| DuplicationError::Conflict(source_year.to_string()))?;
    let fin = NaiveDate::new(source_year + 1, 1, 1)
        .map_err(|_| DuplicationError::Conflict(source_year.to_string()))?;

    // Une directive reste en vigueur jusqu'à la suivante : on regroupe par
    // (compte, devise) pour retrouver celle qui couvre le 1er janvier.
    let mut par_cle: BTreeMap<(String, String), EntreesBudget> = BTreeMap::new();
    for entry in budgets.entries() {
        par_cle
            .entry((
                entry.account.as_str().to_string(),
                entry.currency.as_str().to_string(),
            ))
            .or_default()
            .push((entry.from, entry.amount, entry.interval));
    }

    let shift = jiff::Span::new().years(i64::from(target_year) - i64::from(source_year));
    let factor = Decimal::ONE + percent / Decimal::from(100);
    let cible_janvier = debut
        .checked_add(shift)
        .map_err(|_| DuplicationError::Conflict(debut.to_string()))?;

    let mut out: Vec<Directive> = Vec::new();
    for ((compte, devise), mut entrees) in par_cle {
        entrees.sort_by_key(|(date, _, _)| *date);

        // 1. Budget hérité : la directive en vigueur au 1er janvier vient
        //    d'une année antérieure — matérialisée au 1er janvier cible.
        if let Some((date, montant, intervalle)) =
            entrees.iter().rev().find(|(date, _, _)| *date <= debut)
            && *date < debut
        {
            out.push(ligne(
                cible_janvier,
                &compte,
                &devise,
                *intervalle,
                arrondi(*montant * factor, step),
            ));
        }

        // 2. Directives datées de l'année source : même jour dans l'année
        //    cible (une directive du 1er janvier n'est pas matérialisée deux
        //    fois : elle est ici, et pas dans le budget hérité).
        for (date, montant, intervalle) in entrees
            .iter()
            .filter(|(date, _, _)| date.year() == source_year)
        {
            let new_date = date
                .checked_add(shift)
                .map_err(|_| DuplicationError::Conflict(date.to_string()))?;
            out.push(ligne(
                new_date,
                &compte,
                &devise,
                *intervalle,
                arrondi(*montant * factor, step),
            ));
        }
    }

    if out.is_empty() || !budgets.entries().any(|entry| entry.from < fin) {
        return Err(DuplicationError::EmptySourceYear(source_year));
    }

    // Tri (date, compte, devise) — l'ordre canonique du fichier.
    out.sort_unstable_by(|a, b| match (a, b) {
        (Directive::Custom(x), Directive::Custom(y)) => {
            let account_of = |c: &rustledger_core::Custom| match c.values.first() {
                Some(MetaValue::Account(account)) => account.as_str().to_string(),
                _ => String::new(),
            };
            x.date
                .cmp(&y.date)
                .then_with(|| account_of(x).cmp(&account_of(y)))
                .then_with(|| devise_de(x).cmp(devise_de(y)))
        }
        _ => std::cmp::Ordering::Equal,
    });
    Ok(out)
}

/// Arrondi au multiple **supérieur** du pas, à l'échelle monétaire canonique
/// (2 décimales, ou celle du pas si plus fine).
fn arrondi(montant: Decimal, step: Decimal) -> Decimal {
    ((montant / step).ceil() * step).round_dp(step.scale().max(2))
}

/// Directive `custom "budget"` d'une ligne dupliquée.
fn ligne(
    date: NaiveDate,
    compte: &str,
    devise: &str,
    intervalle: Interval,
    montant: Decimal,
) -> Directive {
    Directive::Custom(
        rustledger_core::Custom::new(date, "budget")
            .with_value(MetaValue::Account(rustledger_core::Account::from(compte)))
            .with_value(MetaValue::String(interval_keyword(intervalle).to_string()))
            .with_value(MetaValue::Amount(Amount::new(
                montant,
                rustledger_core::Currency::from(devise),
            ))),
    )
}

/// Devise du montant d'une directive budget.
fn devise_de(custom: &rustledger_core::Custom) -> &str {
    custom
        .values
        .iter()
        .find_map(|value| match value {
            MetaValue::Amount(amount) => Some(amount.currency.as_str()),
            _ => None,
        })
        .unwrap_or("")
}

/// Le mot-clé d'intervalle canonique (celui écrit dans les fichiers).
#[must_use]
pub fn interval_keyword(interval: Interval) -> &'static str {
    match interval {
        Interval::Day => "daily",
        Interval::Week => "weekly",
        Interval::Month => "monthly",
        Interval::Quarter => "quarterly",
        Interval::Year => "yearly",
    }
}
