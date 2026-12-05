//! Tests de l'écran « Épargne / Allocations » : saisie du montant d'une
//! enveloppe (virgule décimale, milliers, refus des montants négatifs).

use std::collections::BTreeMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use household_core::AllocationsView;
use household_gui::views::epargne_allocations::{Action, UiState, on_key};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn vue(enveloppes: &[(&str, Decimal)]) -> AllocationsView {
    AllocationsView {
        enveloppes: enveloppes
            .iter()
            .map(|(nom, montant)| ((*nom).to_string(), *montant))
            .collect::<BTreeMap<_, _>>(),
        disponible: dec!(30069),
        bloquee: dec!(0),
    }
}

fn touche(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn taper(state: &mut UiState, view: &AllocationsView, texte: &str) {
    for caractere in texte.chars() {
        assert!(
            on_key(touche(KeyCode::Char(caractere)), state, Some(view)).is_none(),
            "la frappe ne doit produire aucune action"
        );
    }
}

#[test]
fn nouvelle_enveloppe_ecrit_la_ligne() {
    // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Nouvelle enveloppe
    let view = vue(&[("Vacances", dec!(2400))]);
    let mut state = UiState::new();

    on_key(touche(KeyCode::Char('n')), &mut state, Some(&view));
    taper(&mut state, &view, "Voiture");
    on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    taper(&mut state, &view, "15000");

    let action = on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    assert_eq!(
        action,
        Some(Action::EcrireAllocation("Voiture".to_string(), dec!(15000)))
    );
    assert!(state.edition.is_none());
    assert!(state.edition_erreur.is_none());
}

#[test]
fn mise_a_jour_enveloppe_existante() {
    // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Mise à jour enveloppe existante
    let view = vue(&[("Vacances", dec!(2400))]);
    let mut state = UiState::new();

    // Entrée : préremplit « 2400 » (première frappe remplace la valeur).
    on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    assert_eq!(state.edition_input.value, "2400");
    taper(&mut state, &view, "3000");

    let action = on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    assert_eq!(
        action,
        Some(Action::EcrireAllocation("Vacances".to_string(), dec!(3000)))
    );
}

#[test]
fn montant_a_zero_est_accepte() {
    // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Montant à zéro (suppression logique)
    let view = vue(&[("EtudesEnfants", dec!(500))]);
    let mut state = UiState::new();

    on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    taper(&mut state, &view, "0");

    let action = on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    assert_eq!(
        action,
        Some(Action::EcrireAllocation(
            "EtudesEnfants".to_string(),
            dec!(0)
        ))
    );
}

#[test]
fn montant_avec_virgule_et_milliers() {
    // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Montant saisi avec une virgule
    let view = vue(&[("Materiel", dec!(10))]);
    let mut state = UiState::new();

    on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    taper(&mut state, &view, "1 200,50");

    let action = on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    assert_eq!(
        action,
        Some(Action::EcrireAllocation(
            "Materiel".to_string(),
            dec!(1200.50)
        ))
    );
}

#[test]
fn montant_negatif_refuse_sans_ecriture() {
    // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Montant négatif refusé
    let view = vue(&[("Vacances", dec!(2400))]);
    let mut state = UiState::new();

    on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    taper(&mut state, &view, "-500");

    let action = on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    assert_eq!(action, None, "aucune écriture demandée");
    assert!(state.edition.is_some(), "le champ reste en édition");
    assert_eq!(state.edition_input.value, "-500", "texte conservé");
    let motif = state.edition_erreur.as_deref().unwrap_or_default();
    assert!(motif.contains("négatif"), "motif affiché : {motif:?}");
}

#[test]
fn montant_illisible_reste_en_edition() {
    let view = vue(&[("Vacances", dec!(2400))]);
    let mut state = UiState::new();

    on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    taper(&mut state, &view, "abc");

    let action = on_key(touche(KeyCode::Enter), &mut state, Some(&view));
    assert_eq!(action, None);
    assert!(state.edition.is_some());
    assert_eq!(state.edition_input.value, "abc");
    let motif = state.edition_erreur.as_deref().unwrap_or_default();
    assert!(!motif.is_empty(), "un motif est affiché");

    // Toute frappe efface le motif et conserve le texte.
    on_key(touche(KeyCode::Backspace), &mut state, Some(&view));
    assert!(state.edition_erreur.is_none());
}
