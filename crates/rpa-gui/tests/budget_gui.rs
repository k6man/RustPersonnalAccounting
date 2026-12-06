//! Tests d'intégration du jalon 6 : view-model budgétaire (grilles),
//! édition de cellule via le writer chirurgical (jalon 3) reflétée dans la
//! grille, génération d'année, préférences rollover.

mod common;

use std::collections::BTreeMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rpa_core::Snapshot;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use rustledger_core::{AccountTypes, Amount, Custom, Directive, MetaValue, NaiveDate};

use rpa_budget::BudgetGrid;
use rpa_gui::app::ActionClique;
use rpa_gui::budget as logique;
use rpa_gui::viewmodel;
use rpa_gui::views::budget;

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
    let nouveau = rpa_budget::writer::set_cell(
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
    let dupliquees = rpa_budget::duplicate_year(&directives, 2026, 2027, dec!(0), dec!(0.01))
        .expect("duplication exacte");
    let nouveau =
        rpa_budget::writer::write_year(&snapshot, 2027, &dupliquees).expect("année écrite");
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
fn directive_apercu(date: &str, compte: &str, montant: Decimal) -> rpa_budget::DirectiveBudget {
    rpa_budget::DirectiveBudget {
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
        2026,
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
        2026,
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
        2026,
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
        2026,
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
        2026,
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
        2026,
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
        2026,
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
        vec![rpa_budget::GridRow {
            account: "Expenses:Test".to_string(),
            currency: "EUR".to_string(),
            cells: [rpa_budget::GridCell {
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
        apercu: rpa_budget::apercu_cellule(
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
        2026,
    );
    etat.edition.as_mut().expect("édition").input.value = "40".to_string();
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        2026,
    );
    assert!(action.is_none(), "aucune écriture avant confirmation");
    assert!(etat.confirmation.is_some(), "le diff est en attente");

    let action = budget::on_key(
        touche(KeyCode::Esc),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        2026,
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
        2026,
    );
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &vues,
        &commentaires_vide(),
        2026,
    );
    assert!(action.is_none(), "montant inchangé : rien à écrire");
    assert!(
        etat.confirmation.is_none(),
        "aucun diff quand le fichier resterait identique"
    );
    assert!(etat.edition.is_none(), "l'édition est refermée");
}

// ------------------------------------ année : navigation et duplication ---

fn grille_minimale() -> BudgetGrid {
    BudgetGrid::avec_lignes(
        2026,
        vec![rpa_budget::GridRow {
            account: "Expenses:Alimentation:Courses".to_string(),
            currency: "EUR".to_string(),
            cells: [rpa_budget::GridCell {
                budgeted: dec!(850.00),
                actual: Decimal::ZERO,
            }; 12],
        }],
    )
}

#[test]
// spec: piloter-budget/Navigation entre les années budgétaires/Année suivante
// spec: piloter-budget/Navigation entre les années budgétaires/Bornes de la navigation
fn navigation_annee_bornee_aux_annees_proposees() {
    let directives = vec![directive_apercu(
        "2026-01-01",
        "Expenses:Alimentation:Courses",
        dec!(850.00),
    )];
    let grille = grille_minimale();
    let mut etat = budget::UiState::nouveau(2026);

    let suivant = |etat: &mut budget::UiState| {
        budget::on_key(
            touche(KeyCode::Char(']')),
            etat,
            Some(&grille),
            &directives,
            &commentaires_vide(),
            2026,
        );
    };
    let precedent = |etat: &mut budget::UiState| {
        budget::on_key(
            touche(KeyCode::Char('[')),
            etat,
            Some(&grille),
            &directives,
            &commentaires_vide(),
            2026,
        );
    };

    suivant(&mut etat);
    assert_eq!(etat.annee, 2027, "année civile + 1 proposée");
    suivant(&mut etat);
    assert_eq!(etat.annee, 2027, "borne haute");

    precedent(&mut etat);
    assert_eq!(etat.annee, 2026);
    precedent(&mut etat);
    assert_eq!(etat.annee, 2026, "borne basse");
}

#[test]
// spec: piloter-budget/Duplication depuis l'écran Budget/Génération réussie
fn duplication_valide_envoie_la_commande_avec_les_parametres() {
    let grille = grille_minimale();
    let mut etat = budget::UiState::nouveau(2026);
    assert!(
        budget::on_key(
            touche(KeyCode::Char('g')),
            &mut etat,
            Some(&grille),
            &[],
            &commentaires_vide(),
            2026,
        )
        .is_none()
    );
    let duplication = etat.duplication.as_mut().expect("modale ouverte");
    duplication.pourcent = rpa_gui::widgets::text_input::TextInput::with_value("2,5");
    duplication.pas = rpa_gui::widgets::text_input::TextInput::with_value("0.50");

    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    assert_eq!(
        action,
        Some(budget::ActionBudget::GenererAnnee {
            source: 2026,
            cible: 2027,
            pourcent: dec!(2.5),
            pas: dec!(0.50),
        }),
        "virgule décimale acceptée, cible = année + 1"
    );
    assert!(etat.duplication.is_none(), "modale fermée après validation");
}

#[test]
// spec: piloter-budget/Duplication depuis l'écran Budget/Pas d'arrondi invalide
fn duplication_refuse_un_pas_nul_sans_envoyer_de_commande() {
    let grille = grille_minimale();
    let mut etat = budget::UiState::nouveau(2026);
    budget::on_key(
        touche(KeyCode::Char('g')),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    etat.duplication.as_mut().expect("modale").pas =
        rpa_gui::widgets::text_input::TextInput::with_value("0");

    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    assert!(action.is_none(), "aucune génération pour un pas nul");
    let duplication = etat.duplication.as_ref().expect("modale toujours ouverte");
    assert!(duplication.erreur.is_some(), "motif affiché");
}

#[test]
// spec: piloter-budget/Duplication depuis l'écran Budget/Année cible déjà budgétée
fn duplication_refusee_si_annee_cible_deja_budgatee_affiche_le_motif() {
    let directives = vec![
        directive_budget("2026-01-01", "Expenses:Test", dec!(100.00)),
        directive_budget("2027-01-01", "Expenses:Test", dec!(110.00)),
    ];
    let apercu = vec![
        directive_apercu("2026-01-01", "Expenses:Test", dec!(100.00)),
        directive_apercu("2027-01-01", "Expenses:Test", dec!(110.00)),
    ];
    let grille = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let mut etat = budget::UiState::nouveau(2026);
    budget::on_key(
        touche(KeyCode::Char('g')),
        &mut etat,
        Some(&grille),
        &apercu,
        &commentaires_vide(),
        2026,
    );
    let action = budget::on_key(
        touche(KeyCode::Enter),
        &mut etat,
        Some(&grille),
        &apercu,
        &commentaires_vide(),
        2026,
    );
    assert!(
        action.is_none(),
        "aucune écriture vers une année déjà budgétée"
    );
    let duplication = etat.duplication.as_ref().expect("modale toujours ouverte");
    let motif = duplication.erreur.as_deref().expect("motif affiché");
    assert!(motif.contains("déjà"), "motif explicite : {motif}");
}

#[test]
// spec: piloter-budget/Duplication depuis l'écran Budget/Annulation
fn duplication_annulee_sans_commande() {
    let grille = grille_minimale();
    let mut etat = budget::UiState::nouveau(2026);
    budget::on_key(
        touche(KeyCode::Char('g')),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    let action = budget::on_key(
        touche(KeyCode::Esc),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    assert!(action.is_none());
    assert!(etat.duplication.is_none(), "modale fermée");
}

#[test]
// spec: piloter-budget/Rollover affiché et basculable/Activation du rollover
fn rollover_bascule_la_famille_de_la_ligne_selectionnee() {
    let grille = grille_minimale();
    let mut etat = budget::UiState::nouveau(2026);
    etat.ligne_selectionne = 0;
    let action = budget::on_key(
        touche(KeyCode::Char('R')),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    assert_eq!(
        action,
        Some(budget::ActionBudget::BasculerRollover(
            "Expenses:Alimentation".to_string()
        )),
        "la préférence vit par famille (deux segments)"
    );
}

#[test]
// spec: piloter-budget/Navigation entre les années budgétaires/Année sans budget
fn annee_sans_budget_affiche_un_etat_explicite() {
    let mut etat = budget::UiState::nouveau(2027);
    let backend = TestBackend::new(100, 20);
    let mut terminal = Terminal::new(backend).expect("terminal de test");
    let mut zones: Vec<(ratatui::layout::Rect, ActionClique)> = Vec::new();
    terminal
        .draw(|f| {
            budget::afficher(
                f,
                f.size(),
                None,
                &mut etat,
                &commentaires_vide(),
                &|_| false,
                &mut zones,
            );
        })
        .expect("rendu sans grille");
    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(
        texte.contains("Aucun budget pour 2027"),
        "état explicite au lieu d'un écran vide : {texte:?}"
    );
}

#[test]
// spec: piloter-budget/Rollover affiché et basculable/Désactivation du rollover
fn rollover_desactive_fait_disparaitre_la_marque_au_rendu_suivant() {
    let grille = grille_minimale();
    let mut etat = budget::UiState::nouveau(2026);
    etat.ligne_selectionne = 0;

    let mut rendu = |actif: bool| {
        let backend = TestBackend::new(120, 24);
        let mut terminal = Terminal::new(backend).expect("terminal de test");
        terminal
            .draw(|f| {
                budget::afficher(
                    f,
                    f.size(),
                    Some(&grille),
                    &mut etat,
                    &commentaires_vide(),
                    &|_| actif,
                    &mut Vec::new(),
                );
            })
            .expect("rendu");
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
    };
    assert!(
        rendu(true).contains('↻'),
        "marque quand la famille est active"
    );
    assert!(
        !rendu(false).contains('↻'),
        "la marque disparaît quand la famille est désactivée"
    );
}

#[test]
// spec: piloter-budget/Rollover affiché et basculable/Affichage du disponible
fn rendu_marque_et_affiche_le_disponible_du_rollover() {
    let grille = grille_minimale();
    let mut etat = budget::UiState::nouveau(2026);
    etat.ligne_selectionne = 0;
    etat.mois_selectionne = 2;
    let backend = TestBackend::new(120, 24);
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
                &|famille| famille == "Expenses:Alimentation",
                &mut zones,
            );
        })
        .expect("rendu");
    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(
        texte.contains('↻'),
        "marque de la famille active : {texte:?}"
    );
    assert!(
        texte.contains("disponible Mar"),
        "disponible du mois sélectionné : {texte:?}"
    );
}

#[test]
fn l_annee_reste_stable_pendant_l_edition() {
    let directives = vec![
        directive_budget("2026-01-01", "Expenses:Alimentation:Courses", dec!(850.00)),
        directive_budget("2027-01-01", "Expenses:Alimentation:Courses", dec!(900.00)),
    ];
    let apercu = vec![
        directive_apercu("2026-01-01", "Expenses:Alimentation:Courses", dec!(850.00)),
        directive_apercu("2027-01-01", "Expenses:Alimentation:Courses", dec!(900.00)),
    ];
    let grille = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let mut etat = budget::UiState::nouveau(2026);
    etat.ligne_selectionne = 0;
    etat.mois_selectionne = 2;

    // Édition d'une cellule : `]` va au champ, pas à la navigation d'année.
    budget::on_key(
        touche(KeyCode::Char('e')),
        &mut etat,
        Some(&grille),
        &apercu,
        &commentaires_vide(),
        2026,
    );
    assert!(etat.edition.is_some(), "édition ouverte");
    budget::on_key(
        touche(KeyCode::Char(']')),
        &mut etat,
        Some(&grille),
        &apercu,
        &commentaires_vide(),
        2026,
    );
    assert_eq!(etat.annee, 2026, "année stable pendant l'édition");

    // Édition d'un commentaire : même garantie.
    budget::on_key(
        touche(KeyCode::Esc),
        &mut etat,
        Some(&grille),
        &apercu,
        &commentaires_vide(),
        2026,
    );
    budget::on_key(
        touche(KeyCode::Char('c')),
        &mut etat,
        Some(&grille),
        &apercu,
        &commentaires_vide(),
        2026,
    );
    budget::on_key(
        touche(KeyCode::Char(']')),
        &mut etat,
        Some(&grille),
        &apercu,
        &commentaires_vide(),
        2026,
    );
    assert_eq!(etat.annee, 2026, "année stable pendant le commentaire");
}
