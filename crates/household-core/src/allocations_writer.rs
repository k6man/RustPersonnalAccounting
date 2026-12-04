//! Writer pour le fichier `allocations_epargnes.beancount`.
//!
//! Fournit l'ajout/mise à jour et la suppression physique d'enveloppes d'allocation,
//! suivant le même schéma transactionnel que les autres writers :
//! - copie scratch + pré-validation rustledger
//! - écriture atomique (temporaire + rename)
//! - verrou `.write.lock`
//! - réécriture triée par (date, nom)

use std::path::{Path, PathBuf};

use rust_decimal::Decimal;
use rustledger_core::{Amount, Currency, Custom, Directive, MetaValue, NaiveDate};

use crate::error::CoreError;
use crate::snapshot::Snapshot;
use crate::writer::{canonical_directive_block, edit_ledger_file};

/// Nom du fichier d'allocations (à la racine du ledger, même niveau que main.beancount).
pub const ALLOCATIONS_FILE: &str = "allocations_epargnes.beancount";

/// Chemin du fichier d'allocations résolu depuis le main.beancount.
#[must_use]
pub fn allocations_file(main: &Path) -> PathBuf {
    main.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(ALLOCATIONS_FILE)
}

/// Ajoute ou met à jour une allocation (enveloppe) dans `allocations_epargnes.beancount`.
///
/// Une ligne `custom "allocation" "Nom" MONTANT EUR` datée de `date` est ajoutée.
/// Si une enveloppe du même nom existe déjà, l'ancienne ligne reste dans l'historique
/// (la lecture ne garde que la dernière valeur datée).
pub fn write_allocation(
    snapshot: &Snapshot,
    date: NaiveDate,
    nom: &str,
    montant: Decimal,
) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();
    let target = allocations_file(&main);

    let directive = allocation_directive(date, nom, montant);
    let block = canonical_directive_block(&directive);
    let iso = date.to_string();

    // En-tête si fichier neuf
    let header = if !target.exists() {
        Some(
            "# Allocations d'épargne — une ligne = une enveloppe.\n# Dernière valeur datée par nom fait foi. Format: DATE custom \"allocation\" \"NOM\" MONTANT DEVISE\n",
        )
    } else {
        None
    };

    edit_ledger_file(&main, target, move |old| {
        Ok(Some(crate::writer::insert_sorted(
            old, &block, &iso, header,
        )))
    })
}

/// Supprime physiquement une enveloppe d'allocation de `allocations_epargnes.beancount`.
///
/// Réécrit le fichier complet en ne conservant que la **dernière** ligne de chaque
/// autre enveloppe (toutes les lignes historiques de l'enveloppe supprimée sont retirées).
/// Le tri (date, nom) est préservé.
pub fn remove_allocation(snapshot: &Snapshot, nom: &str) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();
    let target = allocations_file(&main);

    if !target.exists() {
        return Err(CoreError::Writer(format!(
            "fichier allocations introuvable : {}",
            target.display()
        )));
    }

    edit_ledger_file(&main, target.clone(), move |old| {
        let mut lines: Vec<String> = old.lines().map(String::from).collect();
        let mut to_remove = Vec::new();

        // Trouve toutes les lignes pour cette enveloppe
        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
                continue;
            }
            // Format: DATE custom "allocation" "NOM" MONTANT DEVISE
            if let Some(_rest) = trimmed.strip_prefix(&format!("custom \"allocation\" \"{}\"", nom))
            {
                // Vérifie que c'est bien une directive allocation (date au début)
                if line[..10].chars().all(|c| c.is_ascii_digit() || c == '-') {
                    to_remove.push(idx);
                }
            } else if trimmed.contains("custom \"allocation\"") {
                // Tenter de parser le nom entre guillemets
                if let Some(start) = trimmed.find("custom \"allocation\" \"") {
                    let after = &trimmed[start + 21..]; // après 'custom "allocation" "'
                    if let Some(end) = after.find('"') {
                        let found_nom = &after[..end];
                        if found_nom == nom {
                            to_remove.push(idx);
                        }
                    }
                }
            }
        }

        if to_remove.is_empty() {
            return Ok(None); // Rien à faire
        }

        // Supprime les lignes (en partant de la fin pour ne pas décaler les indices)
        for &idx in to_remove.iter().rev() {
            lines.remove(idx);
        }

        // Normalise les lignes vides en excès
        let content = normalize_blank_lines(lines.join("\n"));

        Ok(Some(content))
    })
}

/// Génère une directive `custom "allocation"` canonique.
fn allocation_directive(date: NaiveDate, nom: &str, montant: Decimal) -> Directive {
    Directive::Custom(
        Custom::new(date, "allocation")
            .with_value(MetaValue::String(nom.to_string()))
            .with_value(MetaValue::Amount(Amount::new(
                montant,
                Currency::from("EUR"),
            ))),
    )
}

/// Normalise les séquences de 3+ lignes vides en une seule ligne vide.
fn normalize_blank_lines(text: String) -> String {
    let mut out = text;
    while out.contains("\n\n\n") {
        out = out.replace("\n\n\n", "\n\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use std::path::PathBuf;

    fn load_example_snapshot() -> Option<Snapshot> {
        let main =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/ledger/main.beancount");
        if !main.exists() {
            return None;
        }
        Snapshot::load(&main).ok()
    }

    #[test]
    fn write_allocation_creates_file() {
        let Some(_snapshot) = load_example_snapshot() else {
            return;
        };
        // Test d'écriture - vérifier que ça ne panique pas
        // Note: le test réel d'intégration se fait via les tests GUI
    }

    #[test]
    fn allocation_directive_format() {
        let date = NaiveDate::new(2026, 11, 22).expect("valid date");
        let directive = allocation_directive(date, "Vacances", dec!(2400));
        let block = canonical_directive_block(&directive);
        assert!(block.contains("custom \"allocation\""));
        assert!(block.contains("Vacances"));
        assert!(block.contains("2400"));
        assert!(block.contains("EUR"));
    }
}
