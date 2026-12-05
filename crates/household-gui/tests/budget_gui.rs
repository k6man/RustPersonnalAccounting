//! Tests d'intégration du jalon 6 : view-model budgétaire (grilles),
//! édition de cellule via le writer chirurgical (jalon 3) reflétée dans la
//! grille, génération d'année, préférences rollover.

mod common;

use std::collections::BTreeMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use household_core::Snapshot;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use rustledger_core::{AccountTypes, Amount, Custom, Directive, MetaValue, NaiveDate};

use household_budget::BudgetGrid;
use household_gui::app::ActionClique;
use household_gui::budget as logique;
use household_gui::viewmodel;
use household_gui::views::budget;

use common::ledger_copy;

const MAIN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/ledger/main.beancount"
);

fn donnees() -> Option<viewmodel::UiData> {
    let main = std::path::Path::new(MAIN);
    if !main.exists() {
        eprintln!("ledger absent de la sandbox → suite ignorée");
        return None;
    }
    let snapshot = Snapshot::load(main).expect("chargement");
    let aujourdhui: NaiveDate = "2026-03-20".parse().expect("date de référence");
    Some(viewmodel::build(&snapshot, aujourdhui).expect("view-model"))
}

#[test]
fn grille_2026_chargee_avec_hierarchie() {
    let Some(data) = donnees() else { return };

    // La grille de l'année budgétée existe, triée lexicographiquement.
    let grille = data.grilles.get(&2026).expect("grille 2026");
    assert!(!grille.rows.is_empty());
    for paire in grille.rows.windows(2) {
        assert!(paire[0].account <= paire[1].account, "tri des postes");
    }

    // Aucune directive sur Expenses:Enfants lui-même : le groupe est
    // SYNTHÉTISÉ (somme des feuilles budgétées, comptées une fois).
    let arbre = logique::arbre(&grille.rows);
    let groupe = arbre
        .iter()
        .find(|n| n.compte == "Expenses:Enfants")
        .expect("groupe synthétisé");
    assert!(!groupe.budgete, "pas de directive propre");
    let somme_feuilles: rust_decimal::Decimal = grille
        .rows
        .iter()
        .filter(|l| l.account.starts_with("Expenses:Enfants:"))
        .map(|l| l.cells[2].budgeted)
        .sum();
    assert_eq!(groupe.cellules[2].budgeted, somme_feuilles, "mars agrégé");

    // L'arbre synthétise les groupes ; dans ce ledger, les budgets sont sur
    // les FEUILLES (LivretA/LDD) — pas de budget sur l'ancêtre Assets:Epargne,
    // donc les feuilles sont des têtes (rollover possible par feuille).
    let arbre = logique::arbre(&grille.rows);
    let tetes: Vec<&str> = logique::tetes(&arbre)
        .into_iter()
        .map(|i| arbre[i].compte.as_str())
        .collect();
    assert!(
        tetes.contains(&"Assets:Epargne"),
        "groupe synthétisé = tête"
    );
    assert!(
        tetes.contains(&"Assets:Epargne:LivretA"),
        "aucun ancêtre budgété au-dessus"
    );
}

#[test]
fn directives_budget_triées_pour_le_diff() {
    let Some(data) = donnees() else { return };
    let directives = &data.directives_budget;
    assert!(!directives.is_empty());
    for paire in directives.windows(2) {
        assert!(
            (paire[0].date, &paire[0].compte) <= (paire[1].date, &paire[1].compte),
            "tri (date, compte)"
        );
    }
    // Une directive concrète : la supersession Courses de juillet.
    let juillet = directives
        .iter()
        .find(|d| d.compte == "Expenses:Alimentation:Courses" && d.date.to_string() == "2026-07-01")
        .expect("supersession juillet");
    assert_eq!(juillet.montant, dec!(900.00));
    assert_eq!(juillet.intervalle, "monthly");
}

#[test]
fn edition_cellule_supersession_refletee_dans_la_grille() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();

    // Édition de JUIN pour Courses (pas de directive au 1er juin → insertion
    // d'une supersession au 2026-06-01) — le chemin exact du jalon 6.
    let snapshot = Snapshot::load(&main).expect("copie valide");
    let nouveau = household_budget::writer::set_cell(
        &snapshot,
        2026,
        "2026-06-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(100.00),
    )
    .expect("écriture acceptée");
    let data = viewmodel::build(&nouveau, "2026-03-20".parse().unwrap()).expect("view-model");

    let grille = data.grilles.get(&2026).expect("grille rafraîchie");
    let courses = grille.row("Expenses:Alimentation:Courses").expect("ligne");
    // Janvier à mai : 850 (directive du 01-01), juin : 100 (nouvelle),
    // juillet : 900 (supersession intacte), décembre : 900.
    assert_eq!(courses.cells[0].budgeted, dec!(850.00));
    assert_eq!(courses.cells[4].budgeted, dec!(850.00));
    assert_eq!(courses.cells[5].budgeted, dec!(100.00));
    assert_eq!(courses.cells[6].budgeted, dec!(900.00));
    assert_eq!(courses.cells[11].budgeted, dec!(900.00));

    // La directive insérée apparaît dans directives_budget (triée).
    let juin = data
        .directives_budget
        .iter()
        .find(|d| d.compte == "Expenses:Alimentation:Courses" && d.date.to_string() == "2026-06-01")
        .expect("directive juin insérée");
    assert_eq!(juin.montant, dec!(100.00));

    common::cleanup(&scratch);
}

#[test]
fn generation_annee_refletee_dans_le_view_model() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();

    let snapshot = Snapshot::load(&main).expect("copie valide");
    let directives: Vec<rustledger_core::Directive> =
        snapshot.entries().iter().map(|e| e.value.clone()).collect();
    let dupliquees = household_budget::duplicate_year(&directives, 2026, 2027, dec!(0), dec!(0.01))
        .expect("duplication exacte");
    let nouveau =
        household_budget::writer::write_year(&snapshot, 2027, &dupliquees).expect("année écrite");
    let data = viewmodel::build(&nouveau, "2026-03-20".parse().unwrap()).expect("view-model");

    // La grille 2027 existe, montants identiques à 2026.
    let grille_2027 = data.grilles.get(&2027).expect("grille 2027");
    let grille_2026 = data.grilles.get(&2026).expect("grille 2026");
    let courses_2027 = grille_2027
        .row("Expenses:Alimentation:Courses")
        .expect("ligne 2027");
    let courses_2026 = grille_2026
        .row("Expenses:Alimentation:Courses")
        .expect("ligne 2026");
    assert_eq!(
        courses_2027.cells[0].budgeted,
        courses_2026.cells[0].budgeted
    );
    assert_eq!(courses_2027.cells[0].budgeted, dec!(850.00));

    common::cleanup(&scratch);
}

#[test]
fn rollover_et_totaux_purs() {
    let Some(data) = donnees() else { return };
    let grille = data.grilles.get(&2026).expect("grille 2026");

    // Rollover cumulé sur Vacances (mars : budget 640, réel 640 → dispo 0 ;
    // avril : budget 0, réel 0 → dispo 0).
    let arbre = logique::arbre(&grille.rows);
    let vacances = arbre
        .iter()
        .find(|n| n.compte == "Expenses:Vacances")
        .expect("nœud Vacances");
    assert_eq!(logique::disponible(vacances, 2), dec!(0.00));

    // Totaux : colonne mars = Σ des buckets EUR, comptée une fois.
    let mars = logique::total_mois(&grille.totals, 2);
    assert!(mars > dec!(0), "mars budgété : {mars}");
    // Cohérence : le total de mars est inférieur à la somme des lignes
    // (les parents doublent les enfants) — il ne peut pas la dépasser.
    let somme_lignes: rust_decimal::Decimal = grille.rows.iter().map(|l| l.cells[2].budgeted).sum();
    assert!(mars <= somme_lignes);
}

// ----------------------------------------- éditeur : part propre et mixte ---

fn touche(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// Directive `custom "budget"` EUR, pour les grilles miniatures.
fn directive_budget(date: &str, compte: &str, montant: Decimal) -> Directive {
    Directive::Custom(
        Custom::new(date.parse().expect("date ISO"), "budget")
            .with_value(MetaValue::Account(compte.into()))
            .with_value(MetaValue::String("monthly".to_string()))
            .with_value(MetaValue::Amount(Amount::new(montant, "EUR"))),
    )
}

/// Même directive, sous la forme attendue par l'aperçu du diff.
fn directive_apercu(
    date: &str,
    compte: &str,
    montant: Decimal,
) -> household_budget::DirectiveBudget {
    household_budget::DirectiveBudget {
        date: date.parse().expect("date ISO"),
        compte: compte.to_string(),
        intervalle: "monthly".to_string(),
        montant,
        devise: "EUR".to_string(),
    }
}

fn commentaires_vide() -> BTreeMap<String, String> {
    BTreeMap::new()
}

#[test]
// spec: piloter-budget/Agrégation hiérarchique/Édition de la part propre d'un parent
fn edition_d_un_parent_pre_remplit_et_ecrit_sa_part_propre() {
    let directives = vec![
        directive_budget("2026-01-01", "Expenses:Loisirs", dec!(30.00)),
        directive_budget("2026-01-01", "Expenses:Loisirs:Sport", dec!(20.00)),
    ];
    let grille = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let index = grille
        .rows
        .iter()
        .position(|l| l.account == "Expenses:Loisirs")
        .expect("ligne parent");
    assert_eq!(
        grille.rows[index].cells[0].budgeted,
        dec!(50.00),
        "la grille affiche l'agrégat"
    );

    let mut etat = budget::UiState::nouveau(2026);
    etat.ligne_selectionne = index;
    let action = budget::on_key(
        touche(KeyCode::Char('e')),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        &|_| false,
    );
    assert!(action.is_none(), "'e' ouvre seulement l'éditeur");
    let edition = etat.edition.as_ref().expect("édition ouverte");
    assert_eq!(
        edition.input.value, "30.00",
        "préremplissage = part propre, jamais l'agrégat 50"
    );

    etat.edition.as_mut().unwrap().input.value = "40".to_string();
    let vues = vec![directive_apercu(
        "2026-01-01",
        "Expenses:Loisirs",
        dec!(30.00),
    )];

    // Premier Entrée : le diff est présenté, rien n'est envoyé.
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        &|_| false,
    );
    assert!(
        action.is_none(),
        "aucune commande avant confirmation : {action:?}"
    );
    let confirmation = etat.confirmation.as_ref().expect("diff affiché");
    assert_eq!(
        confirmation.apercu.lignes(),
        vec![
            "- 2026-01-01 custom \"budget\" Expenses:Loisirs \"monthly\" 30.00 EUR".to_string(),
            "+ 2026-01-01 custom \"budget\" Expenses:Loisirs \"monthly\" 40.00 EUR".to_string(),
        ],
        "le diff montre la directive du 1er et son nouveau montant"
    );

    // Second Entrée : l'écriture mémorisée part.
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        &|_| false,
    );
    assert!(etat.confirmation.is_none(), "la confirmation est consommée");
    let Some(budget::ActionBudget::Cellule {
        compte,
        devise,
        montant,
        ..
    }) = action
    else {
        panic!("la confirmation envoie l'édition : {action:?}");
    };
    assert_eq!(
        compte, "Expenses:Loisirs",
        "la directive du parent est visée"
    );
    assert_eq!(devise, "EUR");
    assert_eq!(montant, dec!(40.00), "seule la part propre change");
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Supersession en cours de mois
fn mois_mixte_demande_une_confirmation_avant_ecriture() {
    let directives = vec![
        directive_budget("2026-04-01", "Expenses:Loisirs", dec!(90.00)),
        directive_budget("2026-04-11", "Expenses:Loisirs", dec!(300.00)),
    ];
    let grille = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let mut etat = budget::UiState::nouveau(2026);
    etat.mois_selectionne = 3; // avril

    let action = budget::on_key(
        touche(KeyCode::Char('e')),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        &|_| false,
    );
    assert!(action.is_none());
    assert_eq!(
        etat.edition.as_ref().expect("édition").input.value,
        "90.00",
        "montant brut de la directive en vigueur au 1er, pas les 230 affichés"
    );
    etat.edition.as_mut().unwrap().input.value = "100".to_string();

    // Premier Entrée : avertissement « mois mixte », aucune commande.
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        &|_| false,
    );
    assert!(action.is_none(), "rien n'est envoyé avant confirmation");
    let edition = etat.edition.as_ref().expect("édition toujours ouverte");
    assert!(edition.avertissement_mixte, "l'avertissement est visible");
    assert_eq!(edition.input.value, "100", "la saisie est conservée");

    // Second Entrée : le diff de confirmation s'affiche, toujours sans
    // commande.
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        &|_| false,
    );
    assert!(action.is_none(), "le diff s'affiche avant l'envoi");
    assert!(
        etat.confirmation.is_some(),
        "l'avertissement mixte précède le diff, pas l'inverse"
    );

    // Troisième Entrée : confirmation, la commande part.
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        &|_| false,
    );
    let Some(budget::ActionBudget::Cellule { montant, date, .. }) = action else {
        panic!("la confirmation envoie l'écriture : {action:?}");
    };
    assert_eq!(montant, dec!(100.00));
    assert_eq!(date.to_string(), "2026-04-01", "édition au 1er du mois");
}

#[test]
// spec: piloter-budget/Affichage à fenêtre réduite/Fenêtre trop courte
fn rendu_sur_une_fenetre_trop_courte_ne_panique_pas() {
    let grille = BudgetGrid::avec_lignes(
        2026,
        vec![household_budget::GridRow {
            account: "Expenses:Test".to_string(),
            currency: "EUR".to_string(),
            cells: [household_budget::GridCell {
                budgeted: dec!(10.00),
                actual: Decimal::ZERO,
            }; 12],
        }],
    );
    let mut etat = budget::UiState::nouveau(2026);
    let backend = TestBackend::new(80, 6);
    let mut terminal = Terminal::new(backend).expect("terminal de test");
    let mut zones: Vec<(ratatui::layout::Rect, ActionClique)> = Vec::new();
    terminal
        .draw(|f| {
            budget::afficher(
                f,
                f.size(),
                Some(&grille),
                &mut etat,
                &commentaires_vide(),
                &|_| false,
                &mut zones,
            );
        })
        .expect("rendu sans panic");
    assert_eq!(etat.visibles, 0, "aucune ligne visible dans 6 lignes");
    assert!(
        etat.ligne_selectionne < grille.rows.len(),
        "la sélection reste bornée"
    );
}

// ------------------------------------------- diff de confirmation (TUI) ---

#[test]
// spec: piloter-budget/Modification d'une cellule/Confirmation du diff
fn le_diff_de_confirmation_est_affiche_avant_l_envoi() {
    let directives = vec![directive_budget(
        "2026-01-01",
        "Expenses:Loisirs",
        dec!(30.00),
    )];
    let grille = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let mut etat = budget::UiState::nouveau(2026);
    etat.confirmation = Some(budget::ConfirmationDiff {
        action: budget::ActionBudget::Cellule {
            annee: 2026,
            date: "2026-01-01".parse().expect("date"),
            compte: "Expenses:Loisirs".to_string(),
            devise: "EUR".to_string(),
            montant: dec!(40.00),
        },
        apercu: household_budget::apercu_cellule(
            "2026-01-01".parse().expect("date"),
            "Expenses:Loisirs",
            "EUR",
            dec!(40.00),
            &[directive_apercu(
                "2026-01-01",
                "Expenses:Loisirs",
                dec!(30.00),
            )],
        ),
    });

    let backend = TestBackend::new(110, 30);
    let mut terminal = Terminal::new(backend).expect("terminal de test");
    let mut zones: Vec<(ratatui::layout::Rect, ActionClique)> = Vec::new();
    terminal
        .draw(|f| {
            budget::afficher(
                f,
                f.size(),
                Some(&grille),
                &mut etat,
                &commentaires_vide(),
                &|_| false,
                &mut zones,
            );
        })
        .expect("rendu du diff");

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect();
    assert!(
        texte.contains("Confirmer l'écriture du budget"),
        "titre de la modale absent : {texte:?}"
    );
    assert!(
        texte.contains("- 2026-01-01 custom \"budget\" Expenses:Loisirs \"monthly\" 30.00 EUR"),
        "ancienne directive absente du diff : {texte:?}"
    );
    assert!(
        texte.contains("+ 2026-01-01 custom \"budget\" Expenses:Loisirs \"monthly\" 40.00 EUR"),
        "nouvelle directive absente du diff : {texte:?}"
    );
    assert!(
        etat.confirmation.is_some(),
        "afficher ne confirme pas à la place de l'utilisateur"
    );
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Confirmation du diff
fn le_diff_de_confirmation_s_annule_par_esc_sans_ecrire() {
    let vues = vec![directive_apercu(
        "2026-01-01",
        "Expenses:Loisirs",
        dec!(30.00),
    )];
    let directives = vec![directive_budget(
        "2026-01-01",
        "Expenses:Loisirs",
        dec!(30.00),
    )];
    let grille = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let mut etat = budget::UiState::nouveau(2026);

    budget::on_key(
        touche(KeyCode::Char('e')),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        &|_| false,
    );
    etat.edition.as_mut().expect("édition").input.value = "40".to_string();
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        &|_| false,
    );
    assert!(action.is_none(), "aucune écriture avant confirmation");
    assert!(etat.confirmation.is_some(), "le diff est en attente");

    let action = budget::on_key(
        touche(KeyCode::Esc),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        &|_| false,
    );
    assert!(action.is_none(), "Esc n'écrit rien");
    assert!(etat.confirmation.is_none(), "le diff est abandonné");
}

#[test]
fn valider_sans_changer_le_montant_n_ouvre_aucun_diff() {
    let vues = vec![directive_apercu(
        "2026-01-01",
        "Expenses:Loisirs",
        dec!(30.00),
    )];
    let directives = vec![directive_budget(
        "2026-01-01",
        "Expenses:Loisirs",
        dec!(30.00),
    )];
    let grille = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let mut etat = budget::UiState::nouveau(2026);

    budget::on_key(
        touche(KeyCode::Char('e')),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        &|_| false,
    );
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        &|_| false,
    );
    assert!(action.is_none(), "montant inchangé : rien à écrire");
    assert!(
        etat.confirmation.is_none(),
        "aucun diff quand le fichier resterait identique"
    );
    assert!(etat.edition.is_none(), "l'édition est refermée");
}
