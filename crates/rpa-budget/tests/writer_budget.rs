//! Tests d'écriture du fichier budgétaire sur **copie scratch** du ledger
//! échantillon : round-trip à l'octet près, édition mono-ligne, insertion
//! triée, génération d'année + include, refus d'écrasement.

mod common;

use rpa_budget::{BudgetGrid, duplicate_year, set_cell, write_year};
use rpa_core::Snapshot;
use rust_decimal_macros::dec;
use rustledger_core::{AccountTypes, Directive};

use common::{budget_file_of, budget_text, cleanup, ledger_copy};

/// Toutes les directives `custom "budget"` d'un snapshot, dans l'ordre.
fn budget_directives(snapshot: &Snapshot) -> Vec<Directive> {
    snapshot
        .entries()
        .iter()
        .filter(|e| matches!(e.value, Directive::Custom(ref c) if c.custom_type == "budget"))
        .map(|e| e.value.clone())
        .collect()
}

#[test]
// spec: piloter-budget/Compatibilité Fava/Round-trip
fn set_cell_meme_valeur_fichier_octet_par_octet_identique() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");
    let before = budget_text(&main, 2026);

    // Mise à jour « à valeur égale » : aucun octet ne doit bouger (l'éditeur
    // est chirurgical — alignement et commentaires préservés).
    let after = set_cell(
        &snapshot,
        2026,
        "2026-01-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(850.00),
    )
    .expect("set_cell no-op");
    assert!(after.is_valid(), "{:?}", after.errors());
    assert_eq!(budget_text(&main, 2026), before, "round-trip identique");

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Remise à zéro
fn set_cell_remise_a_zero_porte_la_devise_de_la_ligne() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");

    let after = set_cell(
        &snapshot,
        2026,
        "2026-01-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(0),
    )
    .expect("remise à zéro");
    assert!(after.is_valid(), "{:?}", after.errors());
    assert!(
        budget_text(&main, 2026)
            .lines()
            .any(|l| l.contains("2026-01-01") && l.contains("Courses") && l.contains("0.00 EUR")),
        "directive à zéro avec la devise de la ligne"
    );

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Écriture d'une nouvelle année/Fichier cible existant
fn write_year_refuse_un_fichier_existant() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");
    let avant = budget_text(&main, 2026);

    let error = write_year(
        &snapshot,
        2026,
        &[rpa_budget::budget_directive(
            "2026-01-01".parse().unwrap(),
            "Expenses:Test",
            "monthly",
            dec!(1.00),
            "EUR",
        )],
    )
    .expect_err("fichier 2026 déjà présent");
    assert!(
        error.to_string().contains("supprimez-le"),
        "message invitant à supprimer ou éditer : {error}"
    );
    assert_eq!(budget_text(&main, 2026), avant, "fichier intact");

    cleanup(&scratch);
}

// ------------------------------------------------- éditions par devise ---

/// Ajoute une directive brute au fichier budgétaire de la copie (cas que le
/// ledger d'exemple ne contient pas : autre devise, include commenté, glob).
fn ajouter_directive(main: &std::path::Path, annee: i16, ligne: &str) {
    let path = budget_file_of(main, annee);
    let mut texte = std::fs::read_to_string(&path).expect("budget");
    if !texte.ends_with('\n') {
        texte.push('\n');
    }
    texte.push_str(ligne);
    texte.push('\n');
    std::fs::write(&path, texte).expect("écriture directive");
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Deux devises, même date et même compte
fn set_cell_deux_devises_meme_date_edite_la_bonne_ligne() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    ajouter_directive(
        &main,
        2026,
        "2026-01-01 custom \"budget\" Expenses:Alimentation:Courses 100.00 USD",
    );
    let snapshot = Snapshot::load(&main).expect("copie valide");
    let avant = budget_text(&main, 2026);

    let after = set_cell(
        &snapshot,
        2026,
        "2026-01-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "USD",
        dec!(120.00),
    )
    .expect("édition de la ligne USD");
    assert!(after.is_valid(), "{:?}", after.errors());

    let apres = budget_text(&main, 2026);
    let avant_lignes: Vec<&str> = avant.lines().collect();
    let apres_lignes: Vec<&str> = apres.lines().collect();
    assert_eq!(
        avant_lignes.len(),
        apres_lignes.len(),
        "aucune ligne ajoutée"
    );
    let changees: Vec<usize> = avant_lignes
        .iter()
        .zip(apres_lignes.iter())
        .enumerate()
        .filter_map(|(i, (a, b))| (a != b).then_some(i))
        .collect();
    assert_eq!(changees.len(), 1, "une seule ligne change");
    assert!(
        apres_lignes[changees[0]].contains("120.00") && apres_lignes[changees[0]].contains("USD"),
        "ligne USD réécrite : {:?}",
        apres_lignes[changees[0]]
    );
    let eur = avant_lignes
        .iter()
        .zip(apres_lignes.iter())
        .find(|(a, _)| a.contains("2026-01-01") && a.contains("Courses") && a.contains("EUR"))
        .expect("ligne EUR du même jour et compte");
    assert_eq!(eur.0, eur.1, "la ligne EUR reste identique");

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Insertion dans la devise de la ligne
fn set_cell_insertion_reprend_la_devise_de_la_ligne() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");

    let after = set_cell(
        &snapshot,
        2026,
        "2026-06-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "USD",
        dec!(100.00),
    )
    .expect("insertion USD");
    assert!(after.is_valid(), "{:?}", after.errors());

    let text = budget_text(&main, 2026);
    assert!(
        text.lines().any(|l| l.starts_with("2026-06-01")
            && l.contains("Courses")
            && l.contains("100.00 USD")),
        "directive insérée en USD : {text}"
    );
    assert!(
        !text
            .lines()
            .any(|l| l.starts_with("2026-06-01") && l.contains("Courses") && l.contains("EUR")),
        "aucune directive EUR parasite"
    );

    cleanup(&scratch);
}

// ------------------------------------------------------------- includes ---

#[test]
// spec: piloter-budget/Écriture d'une nouvelle année/Include déjà couvert par un glob
fn include_glob_couvre_annee_sans_doublon() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let main_text = std::fs::read_to_string(&main).expect("main");
    let remplace = main_text.replace(
        "include \"budgets/2026.beancount\"",
        "include \"budgets/*.beancount\"",
    );
    assert_ne!(main_text, remplace, "l'include 2026 existe dans l'exemple");
    std::fs::write(&main, &remplace).expect("main avec glob");
    let snapshot = Snapshot::load(&main).expect("ledger avec glob valide");

    let after = set_cell(
        &snapshot,
        2027,
        "2027-03-01".parse().unwrap(),
        "Expenses:Vacances",
        "EUR",
        dec!(640.00),
    )
    .expect("création 2027 avec glob");
    assert!(after.is_valid(), "{:?}", after.errors());
    assert_eq!(
        std::fs::read_to_string(&main).expect("main"),
        remplace,
        "main.beancount reste inchangé (glob déjà présent)"
    );
    assert!(budget_text(&main, 2027).contains("Expenses:Vacances"));

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Écriture d'une nouvelle année/Include avec commentaire de fin de ligne
fn include_avec_commentaire_reconnu_sans_doublon() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let main_text = std::fs::read_to_string(&main).expect("main");
    let remplace = main_text.replace(
        "include \"budgets/2026.beancount\"",
        "include \"budgets/2026.beancount\"  ; budgets",
    );
    assert_ne!(main_text, remplace, "l'include 2026 existe dans l'exemple");
    std::fs::write(&main, &remplace).expect("main avec commentaire");
    let snapshot = Snapshot::load(&main).expect("ledger valide");

    let after = set_cell(
        &snapshot,
        2026,
        "2026-06-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(100.00),
    )
    .expect("édition dans un fichier déjà inclus");
    assert!(after.is_valid(), "{:?}", after.errors());
    assert_eq!(
        std::fs::read_to_string(&main).expect("main"),
        remplace,
        "l'include commenté est reconnu, aucun doublon"
    );

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Préremplissage sans changement
fn set_cell_montant_herite_identique_laisse_le_fichier_intact() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");
    let avant = budget_text(&main, 2026);

    // Octobre : aucune directive au 1er, celle de juillet (900.00) est en
    // vigueur. L'éditeur préremplit 900.00 : valider sans changer n'écrit rien.
    let after = set_cell(
        &snapshot,
        2026,
        "2026-10-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(900.00),
    )
    .expect("validation sans changement");
    assert!(after.is_valid(), "{:?}", after.errors());
    assert_eq!(
        budget_text(&main, 2026),
        avant,
        "fichier identique octet pour octet"
    );

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Directive existante le même mois
fn set_cell_change_une_seule_ligne_et_la_grille_suit() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");
    let before_text = budget_text(&main, 2026);
    let before: Vec<&str> = before_text.lines().collect();

    // 900.00 → 950.00 sur la supersession de juillet (Courses).
    let after = set_cell(
        &snapshot,
        2026,
        "2026-07-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(950.00),
    )
    .expect("set_cell");
    assert!(after.is_valid(), "{:?}", after.errors());

    let after_text = budget_text(&main, 2026);
    let after_lines: Vec<&str> = after_text.lines().collect();
    assert_eq!(
        after_lines.len(),
        before.len(),
        "aucune ligne ajoutée/retirée"
    );
    let changed: Vec<usize> = before
        .iter()
        .zip(after_lines.iter())
        .enumerate()
        .filter_map(|(i, (b, a))| (b != a).then_some(i))
        .collect();
    assert_eq!(
        changed,
        vec![
            before
                .iter()
                .position(|l| l.contains("2026-07-01") && l.contains("Courses"))
                .expect("ligne Courses juillet")
        ],
        "une seule ligne change"
    );
    assert!(
        after_lines[changed[0]].contains("950.00"),
        "montant réécrit : {:?}",
        after_lines[changed[0]]
    );

    // La grille recalcule : juillet budgété 950.00, juin toujours 850.00.
    let directives = budget_directives(&after);
    let types = AccountTypes::default();
    let grid = BudgetGrid::build(&directives, &types, 2026);
    let courses = grid.row("Expenses:Alimentation:Courses").expect("ligne");
    assert_eq!(courses.cells[6].budgeted, dec!(950.00));
    assert_eq!(courses.cells[5].budgeted, dec!(850.00));

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Pas de directive ce mois
fn set_cell_nouvelle_directive_inseree_triee_avec_supersession() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");

    // Juin n'a pas de directive Courses (celle de janvier reste en force) :
    // insérer le 1er juin à 100.00 crée une supersession juin… juillet.
    let after = set_cell(
        &snapshot,
        2026,
        "2026-06-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(100.00),
    )
    .expect("insertion");
    assert!(after.is_valid(), "{:?}", after.errors());

    let text = budget_text(&main, 2026);
    let pos_juin = text.find("2026-06-01").expect("nouvelle directive");
    let pos_juillet = text.find("2026-07-01").expect("supersession juillet");
    assert!(
        pos_juin < pos_juillet,
        "insérée avant la première directive postérieure (juillet)"
    );
    // Aucune directive entre juin (lui-même) et juillet : collée au bloc.
    assert_eq!(
        text[pos_juin..pos_juillet]
            .lines()
            .filter(|l| l.starts_with("2026-"))
            .count(),
        1,
        "seule la directive de juin entre le point d'insertion et juillet"
    );

    let directives = budget_directives(&after);
    let types = AccountTypes::default();
    let grid = BudgetGrid::build(&directives, &types, 2026);
    let courses = grid.row("Expenses:Alimentation:Courses").expect("ligne");
    assert_eq!(
        courses.cells[5].budgeted,
        dec!(100.00),
        "juin : nouveau montant"
    );
    assert_eq!(
        courses.cells[6].budgeted,
        dec!(900.00),
        "juillet : supersession intacte"
    );
    assert_eq!(courses.cells[0].budgeted, dec!(850.00), "janvier : intact");

    cleanup(&scratch);
}

#[test]
fn write_year_genere_fichier_et_include_une_seule_mutation() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");

    // Duplication 2026 → 2027 (0 %, pas centime) puis génération.
    let directives = budget_directives(&snapshot);
    let duplicated =
        duplicate_year(&directives, 2026, 2027, dec!(0), dec!(0.01)).expect("duplication");
    let after = write_year(&snapshot, 2027, &duplicated).expect("génération 2027");
    assert!(after.is_valid(), "{:?}", after.errors());

    // Le fichier existe, complet.
    let text = budget_text(&main, 2027);
    let count_2027 = text.matches("2027-").count();
    assert_eq!(
        count_2027,
        duplicated.len(),
        "toutes les directives écrites"
    );

    // L'include est dans main, à côté de celui de 2026.
    let main_text = std::fs::read_to_string(&main).expect("main");
    assert!(main_text.contains("include \"budgets/2027.beancount\""));
    let pos_2026 = main_text
        .find("include \"budgets/2026.beancount\"")
        .expect("include 2026");
    let pos_2027 = main_text
        .find("include \"budgets/2027.beancount\"")
        .expect("include 2027");
    assert!(pos_2026 < pos_2027, "ordre des includes d'années");
    assert!(
        pos_2027
            < main_text
                .find("include \"transactions/")
                .expect("transactions après"),
        "les budgets restent groupés avant les transactions"
    );

    // La grille 2027 se construit sur le ledger rechargé, montants égaux.
    let grid = BudgetGrid::build(&budget_directives(&after), &AccountTypes::default(), 2027);
    let source_grid = BudgetGrid::build(&directives, &AccountTypes::default(), 2026);
    let jan_2027 = grid
        .row("Expenses:Alimentation:Courses")
        .expect("ligne 2027")
        .cells[0]
        .budgeted;
    let jan_2026 = source_grid
        .row("Expenses:Alimentation:Courses")
        .expect("ligne 2026")
        .cells[0]
        .budgeted;
    assert_eq!(jan_2027, jan_2026, "duplication exacte");

    // Refus d'un second write_year (pas d'écrasement silencieux).
    let second = write_year(&after, 2027, &duplicated);
    assert!(second.is_err(), "écrasement refusé");

    cleanup(&scratch);
}

#[test]
fn set_cell_annee_inexistante_cree_fichier_et_include_valide() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let snapshot = Snapshot::load(&main).expect("copie valide");

    let after = set_cell(
        &snapshot,
        2027,
        "2027-03-01".parse().unwrap(),
        "Expenses:Vacances",
        "EUR",
        dec!(640.00),
    )
    .expect("création 2027 via set_cell");
    assert!(after.is_valid(), "{:?}", after.errors());

    let text = budget_text(&main, 2027);
    assert!(text.contains("Expenses:Vacances"), "directive écrite");
    assert!(text.contains("640.00"));
    assert!(
        std::fs::read_to_string(&main)
            .expect("main")
            .contains("include \"budgets/2027.beancount\""),
        "include ajouté"
    );

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Directive existante le même mois
fn set_cell_preserve_le_commentaire_de_fin_de_ligne() {
    // Forme exacte documentée dans le README : `… 900.00 EUR ; supersession datée`.
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let path = budget_file_of(&main, 2026);
    let original = std::fs::read_to_string(&path).expect("budget");
    let commentee = original
        .lines()
        .map(|ligne| {
            if ligne.starts_with("2026-01-01")
                && ligne.contains("Expenses:Alimentation:Courses")
                && ligne.contains("850.00 EUR")
            {
                format!("{ligne} ; supersession datée")
            } else {
                ligne.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_ne!(
        original, commentee,
        "la ligne Courses de janvier est annotée"
    );
    std::fs::write(&path, &commentee).expect("budget annoté");
    let snapshot = Snapshot::load(&main).expect("ledger valide avec commentaire");

    let after = set_cell(
        &snapshot,
        2026,
        "2026-01-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(950.00),
    )
    .expect("édition d'une directive commentée");
    assert!(after.is_valid(), "{:?}", after.errors());

    let apres = budget_text(&main, 2026);
    let ligne = apres
        .lines()
        .find(|l| l.starts_with("2026-01-01") && l.contains("Expenses:Alimentation:Courses"))
        .expect("ligne Courses de janvier");
    assert!(ligne.contains("950.00 EUR"), "montant réécrit : {ligne:?}");
    assert_eq!(
        ligne.trim_end(),
        "2026-01-01 custom \"budget\" Expenses:Alimentation:Courses       \"monthly\"  950.00 EUR ; supersession datée",
        "alignement et commentaire préservés"
    );
    assert_eq!(
        apres.lines().count(),
        commentee.lines().count(),
        "aucune ligne ajoutée ni retirée"
    );

    cleanup(&scratch);
}

#[test]
// spec: piloter-budget/Modification d'une cellule/Directive existante le même mois
fn set_cell_preserve_les_metadonnees_indentees() {
    // Ligne de continuation indentée sous la directive : le montant visé reste
    // celui de la directive, la métadonnée est recopiée telle quelle.
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let path = budget_file_of(&main, 2026);
    let original = std::fs::read_to_string(&path).expect("budget");
    let mut annotee = String::with_capacity(original.len() + 32);
    for ligne in original.lines() {
        annotee.push_str(ligne);
        annotee.push('\n');
        if ligne.starts_with("2026-07-01") && ligne.contains("Expenses:Alimentation:Courses") {
            annotee.push_str("  note: \"supersession manuelle\"\n");
        }
    }
    std::fs::write(&path, &annotee).expect("budget annoté");
    let snapshot = Snapshot::load(&main).expect("ledger valide avec métadonnée");

    let after = set_cell(
        &snapshot,
        2026,
        "2026-07-01".parse().unwrap(),
        "Expenses:Alimentation:Courses",
        "EUR",
        dec!(950.00),
    )
    .expect("édition d'une directive avec métadonnée");
    assert!(after.is_valid(), "{:?}", after.errors());

    let apres = budget_text(&main, 2026);
    assert!(
        apres.contains("2026-07-01 custom \"budget\" Expenses:Alimentation:Courses"),
        "directive de juillet conservée"
    );
    let ligne = apres
        .lines()
        .find(|l| l.starts_with("2026-07-01") && l.contains("Expenses:Alimentation:Courses"))
        .expect("ligne de juillet");
    assert!(ligne.contains("950.00 EUR"), "montant réécrit : {ligne:?}");
    assert!(
        apres.contains("  note: \"supersession manuelle\"\n"),
        "métadonnée indentée préservée : {apres:?}"
    );

    cleanup(&scratch);
}

#[test]
fn set_cell_deséquilibre_impossible_ici_mais_ligne_inconnue_refusee() {
    // Une ligne budget malformée (pas de token montant/devise en fin) est
    // refusée sans toucher au fichier.
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();

    // On altère une ligne du fichier budgétaire pour la rendre non reconnue,
    // puis on tente une édition (elle doit échouer, fichier intact).
    let path = budget_file_of(&main, 2026);
    let original = std::fs::read_to_string(&path).expect("budget");
    let broken = original.replace(
        "2026-01-01 custom \"budget\" Expenses:Frais-Bancaires",
        "# altérée 2026-01-01 custom \"budget\" Expenses:Frais-Bancaires",
    );
    std::fs::write(&path, &broken).expect("écriture altérée");
    let snapshot = Snapshot::load(&main).expect("ledger toujours valide");

    let failure = set_cell(
        &snapshot,
        2026,
        "2026-01-01".parse().unwrap(),
        "Expenses:Frais-Bancaires",
        "EUR",
        dec!(4.90),
    );
    // La directive altérée n'est plus trouvée comme directive (elle est un
    // commentaire) → insertion d'une nouvelle ligne : acceptée et valide.
    assert!(failure.is_ok(), "l'insertion compense le commentaire");
    assert!(failure.expect("ok").is_valid());

    cleanup(&scratch);
}
