//! Gestion des allocations d'épargne (enveloppes d'objectifs sur l'épargne non bloquée).
//!
//! Ce module lit le fichier `allocations_epargnes.beancount` (inclus via
//! `include "allocations_epargnes.beancount"` dans `main.beancount`) et expose
//! les calculs nécessaires à l'onglet "Épargne / Allocations" de la GUI :
//! - lecture des enveloppes (`custom "allocation" "Nom" montant`)
//! - calcul de l'épargne disponible (LivretA + LDD, hors Bloqué)
//! - calcul de l'épargne bloquée (PEE, AssuranceVie…)
//! - totaux alloué / non alloué

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use rustledger_core::{Directive, MetaValue};

use crate::snapshot::Snapshot;

/// Vue consolidée des allocations pour l'affichage GUI.
#[derive(Debug, Clone, Default)]
pub struct AllocationsView {
    /// Enveloppes : nom → montant (dernière valeur datée fait foi).
    pub enveloppes: BTreeMap<String, Decimal>,
    /// Épargne disponible (somme LivretA + LDD, hors comptes Bloqué).
    pub disponible: Decimal,
    /// Épargne bloquée (somme comptes Assets:Epargne:Bloque:*).
    pub bloquee: Decimal,
}

impl AllocationsView {
    /// Total alloué = somme des montants de toutes les enveloppes.
    #[must_use]
    pub fn total_alloue(&self) -> Decimal {
        self.enveloppes.values().copied().sum()
    }

    /// Non alloué = disponible − total_alloué (peut être négatif).
    #[must_use]
    pub fn non_alloue(&self) -> Decimal {
        self.disponible - self.total_alloue()
    }

    /// Vrai si au moins une enveloppe est définie.
    #[must_use]
    pub fn has_enveloppes(&self) -> bool {
        !self.enveloppes.is_empty()
    }
}

/// Extrait les allocations du snapshot : dernière valeur datée par nom d'enveloppe.
///
/// Les directives sont de la forme :
/// `DATE custom "allocation" "Nom" MONTANT DEVISE`
///
/// La dernière occurrence (par date, puis par nom) fait foi.
pub fn parse_allocations(snapshot: &Snapshot) -> BTreeMap<String, Decimal> {
    let mut by_name: BTreeMap<String, (rustledger_core::NaiveDate, String, Decimal)> =
        BTreeMap::new();

    for entry in snapshot.entries() {
        let Directive::Custom(custom) = &entry.value else {
            continue;
        };
        if custom.custom_type != "allocation" {
            continue;
        }
        // rustledger 0.25 : `custom_type` porte "allocation", `values` = [String(nom), Amount(montant, devise)]
        if custom.values.len() < 2 {
            continue;
        }
        let (Some(MetaValue::String(nom)), Some(MetaValue::Amount(amt))) =
            (custom.values.first(), custom.values.get(1))
        else {
            continue;
        };
        // Les totaux de la vue sont en euros : une enveloppe dans une autre
        // devise n'est pas comptée comme des euros (pas de taux ici).
        if amt.currency.as_str() != "EUR" {
            continue;
        }
        let key = (custom.date, nom.as_str().to_string());
        // On garde la plus récente : `>=` pour que, à date égale, la ligne
        // rencontrée en dernier (donc la plus récemment écrite) fasse foi.
        by_name
            .entry(nom.as_str().to_string())
            .and_modify(|existing| {
                if key >= (existing.0, existing.1.clone()) {
                    *existing = (custom.date, nom.as_str().to_string(), amt.number);
                }
            })
            .or_insert((custom.date, nom.as_str().to_string(), amt.number));
    }

    by_name
        .into_iter()
        .map(|(nom, (_, _, montant))| (nom, montant))
        .collect()
}

/// Calcule l'épargne disponible = somme soldes `Assets:Epargne:*` **hors** `Assets:Epargne:Bloque:*`.
///
/// Comptes inclus typiquement : `Assets:Epargne:LivretA`, `Assets:Epargne:LDD`.
/// Comptes exclus : `Assets:Epargne:Bloque:PEE`, `Assets:Epargne:Bloque:AssuranceVie`, etc.
pub fn compute_epargne_disponible(snapshot: &Snapshot) -> Result<Decimal, crate::error::CoreError> {
    let balances = snapshot.balances_at_end()?;
    let mut total = Decimal::ZERO;

    for balance in balances {
        if balance.account.starts_with("Assets:Epargne:")
            && !balance.account.starts_with("Assets:Epargne:Bloque:")
            && let Some(&eur) = balance.amounts.get("EUR")
        {
            total += eur;
        }
    }

    Ok(total)
}

/// Calcule l'épargne bloquée = somme soldes `Assets:Epargne:Bloque:*`.
///
/// Comptes inclus typiquement : `Assets:Epargne:Bloque:PEE`, `Assets:Epargne:Bloque:AssuranceVie`.
pub fn compute_epargne_bloquee(snapshot: &Snapshot) -> Result<Decimal, crate::error::CoreError> {
    let balances = snapshot.balances_at_end()?;
    let mut total = Decimal::ZERO;

    for balance in balances {
        if balance.account.starts_with("Assets:Epargne:Bloque:")
            && let Some(&eur) = balance.amounts.get("EUR")
        {
            total += eur;
        }
    }

    Ok(total)
}

/// Construit la vue complète `AllocationsView` à partir d'un snapshot.
pub fn build_allocations_view(
    snapshot: &Snapshot,
) -> Result<AllocationsView, crate::error::CoreError> {
    let enveloppes = parse_allocations(snapshot);
    let disponible = compute_epargne_disponible(snapshot)?;
    let bloquee = compute_epargne_bloquee(snapshot)?;

    Ok(AllocationsView {
        enveloppes,
        disponible,
        bloquee,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use std::path::{Path, PathBuf};

    fn load_example_snapshot() -> Option<Snapshot> {
        let main =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/ledger/main.beancount");
        if !main.exists() {
            return None;
        }
        Snapshot::load(&main).ok()
    }

    /// Écrit un `main.beancount` minimal dans un répertoire temporaire dédié.
    fn scratch_main(contenu: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "rpa-alloc-tests-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("scratch allocations");
        let main = dir.join("main.beancount");
        std::fs::write(&main, contenu).expect("écriture du main.beancount scratch");
        main
    }

    fn cleanup(main: &Path) {
        if let Some(dir) = main.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    // spec: ouvrir-ledger/Prise en charge du fichier allocations_epargnes.beancount/Include allocations absent
    #[test]
    fn parse_allocations_empty_when_no_file() {
        // spec: epargne-allocations/Lecture du fichier allocations/Fichier allocations absent
        let main = scratch_main("; ledger sans allocations\n");
        let snapshot = Snapshot::load(&main).expect("chargement du ledger scratch");
        assert!(
            snapshot.is_valid(),
            "sans include allocations, le ledger reste valide : {:?}",
            snapshot
                .errors()
                .iter()
                .map(|e| e.code.clone())
                .collect::<Vec<_>>()
        );
        assert!(parse_allocations(&snapshot).is_empty());
        cleanup(&main);
    }

    #[test]
    fn include_declare_sans_fichier_echoue() {
        // spec: ouvrir-ledger/Prise en charge du fichier allocations_epargnes.beancount/Fichier allocations introuvable mais include déclaré
        let main = scratch_main("include \"allocations_epargnes.beancount\"\n");
        let snapshot = Snapshot::load(&main).expect("le chargement aboutit");
        // Le loader ne fait pas échouer le chargement : l'include introuvable
        // remonte comme erreur du ledger (bannière d'erreurs de la GUI).
        assert!(
            !snapshot.is_valid(),
            "include introuvable → ledger invalide"
        );
        assert!(parse_allocations(&snapshot).is_empty());
        cleanup(&main);
    }

    // spec: ouvrir-ledger/Prise en charge du fichier allocations_epargnes.beancount/Include allocations présent
    #[test]
    fn include_allocations_present_charge_les_enveloppes() {
        let main = scratch_main("include \"allocations_epargnes.beancount\"\n");
        let fichier = main
            .parent()
            .expect("répertoire scratch")
            .join("allocations_epargnes.beancount");
        std::fs::write(
            &fichier,
            "2026-01-01 custom \"allocation\" \"Vacances\" 2400.00 EUR\n",
        )
        .expect("écriture du fichier allocations");

        let snapshot = Snapshot::load(&main).expect("le chargement réussit");
        assert!(
            snapshot.is_valid(),
            "include présent et fichier là : ledger valide, erreurs : {:?}",
            snapshot
                .errors()
                .iter()
                .map(|e| e.code.clone())
                .collect::<Vec<_>>()
        );
        let allocs = parse_allocations(&snapshot);
        assert_eq!(
            allocs.get("Vacances"),
            Some(&dec!(2400)),
            "les directives custom \"allocation\" sont exposées : {allocs:?}"
        );
        cleanup(&main);
    }

    #[test]
    fn parse_allocations_exemple() {
        // spec: epargne-allocations/Lecture du fichier allocations/Fichier allocations présent avec plusieurs enveloppes
        // spec: epargne-allocations/Lecture du fichier allocations/Enveloppe à zéro
        let Some(snapshot) = load_example_snapshot() else {
            return;
        };
        let allocs = parse_allocations(&snapshot);
        assert_eq!(allocs.len(), 4, "{allocs:?}");
        assert_eq!(allocs.get("Vacances"), Some(&dec!(2400)));
        assert_eq!(allocs.get("Auto"), Some(&dec!(1200)));
        assert_eq!(allocs.get("Travaux"), Some(&dec!(6250)));
        assert_eq!(allocs.get("EtudesEnfants"), Some(&Decimal::ZERO));
    }

    #[test]
    fn parse_allocations_last_value_wins() {
        // spec: epargne-allocations/Lecture du fichier allocations/Fichier allocations présent avec plusieurs enveloppes
        let main = scratch_main(
            "2026-01-01 custom \"allocation\" \"Vacances\" 2400 EUR\n\n\
             2026-02-01 custom \"allocation\" \"Vacances\" 3000 EUR\n",
        );
        let snapshot = Snapshot::load(&main).expect("chargement du ledger scratch");
        assert_eq!(
            parse_allocations(&snapshot).get("Vacances"),
            Some(&dec!(3000))
        );
        cleanup(&main);
    }

    #[test]
    fn compute_epargne_disponible_excludes_bloque() {
        // spec: epargne-allocations/Calcul de l'épargne disponible non bloquée/Comptes LivretA et LDD seulement
        // spec: epargne-allocations/Calcul de l'épargne disponible non bloquée/Compte bloqué présent
        let Some(snapshot) = load_example_snapshot() else {
            return;
        };
        let dispo = compute_epargne_disponible(&snapshot).unwrap();
        // Livret A 19 602,49 + LDD 10 466,99 ; le PEE (12 000) est exclu.
        assert_eq!(dispo, dec!(30069.48));
    }

    #[test]
    fn compute_epargne_bloquee_only_bloque() {
        // spec: epargne-allocations/Calcul de l'épargne bloquée/PEE et AssuranceVie
        // spec: ouvrir-ledger/Comptes Assets:Epargne:Bloque:* dans le plan de comptes/Comptes bloqués ouverts
        let Some(snapshot) = load_example_snapshot() else {
            return;
        };
        let bloquee = compute_epargne_bloquee(&snapshot).unwrap();
        // Avec les comptes d'exemple Bloque:*: PEE (12000) + AssuranceVie (45000)
        assert_eq!(bloquee, dec!(57000));
    }

    #[test]
    fn allocations_view_totals() {
        let mut view = AllocationsView::default();
        view.enveloppes.insert("Vacances".to_string(), dec!(2400));
        view.enveloppes.insert("Auto".to_string(), dec!(1200));
        view.disponible = dec!(30069.48);

        assert_eq!(view.total_alloue(), dec!(3600));
        assert_eq!(view.non_alloue(), dec!(26469.48));
    }

    #[test]
    fn allocations_view_negative_non_alloue() {
        // spec: epargne-allocations/Calcul des totaux alloué et non alloué/Total alloué supérieur à l'épargne disponible
        let mut view = AllocationsView::default();
        view.enveloppes.insert("Vacances".to_string(), dec!(20000));
        view.enveloppes.insert("Travaux".to_string(), dec!(15000));
        view.disponible = dec!(30000);

        assert_eq!(view.total_alloue(), dec!(35000));
        assert_eq!(view.non_alloue(), dec!(-5000));
    }
}
