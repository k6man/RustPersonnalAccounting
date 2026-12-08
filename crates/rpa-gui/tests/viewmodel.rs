//! Tests d'intégration du view-model : assemblage depuis le ledger réel
//! (aucune GUI — les structs sont purs).

use rpa_core::Snapshot;
use rust_decimal_macros::dec;

use rpa_gui::viewmodel::{self, EtatJauge};
use rustledger_core::NaiveDate;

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

// spec: consulter-tableau-de-bord/Soldes des comptes clés/Ledger d'exemple
#[test]
fn soldes_et_patrimoine_du_tableau_de_bord() {
    let Some(data) = donnees() else { return };
    let bord = &data.tableau_de_bord;

    assert_eq!(bord.solde_cc, Some(dec!(6877.39)));
    assert_eq!(bord.solde_livret_a, Some(dec!(19602.49)));
    assert_eq!(bord.solde_ldd, Some(dec!(10466.99)));

    // Patrimoine = CC + LivretA + LDD + Bloque (PEE + AssuranceVie)
    // Equity exclu — l'ouverture historique ne s'annule pas avec les assets.
    assert_eq!(
        bord.patrimoine_net,
        dec!(6877.39) + dec!(19602.49) + dec!(10466.99) + dec!(12000) + dec!(45000)
    );
}

// spec: consulter-tableau-de-bord/Jauges de plafond à trois états/Seuil d'alerte
#[test]
fn jauges_de_plafond_dans_le_vert() {
    let Some(data) = donnees() else { return };
    let bord = &data.tableau_de_bord;

    assert_eq!(bord.jauges.len(), 2, "LivretA + LDD");
    for jauge in &bord.jauges {
        assert_eq!(jauge.etat, EtatJauge::Ok, "{} sous 90 %", jauge.compte);
        assert!(jauge.courant < jauge.plafond);
    }
    let livret = bord
        .jauges
        .iter()
        .find(|j| j.compte == "Assets:Epargne:LivretA")
        .expect("jauge LivretA");
    assert_eq!(livret.plafond, dec!(22950.00));
    assert_eq!(livret.courant, dec!(19602.49));

    // Les trois états de jauge, purement calculés.
    assert_eq!(EtatJauge::of(dec!(1), dec!(2)), EtatJauge::Ok);
    assert_eq!(
        EtatJauge::of(dec!(21), dec!(22)),
        EtatJauge::Alerte,
        "≥ 90 %"
    );
    assert_eq!(EtatJauge::of(dec!(23), dec!(22)), EtatJauge::Depassement);
    // Bornes exactes de la spec : alerte à 90 % pile, normale juste en
    // dessous, encore alerte à 100 % pile (le dépassement est au-delà).
    assert_eq!(EtatJauge::of(dec!(9), dec!(10)), EtatJauge::Alerte, "90 %");
    assert_eq!(
        EtatJauge::of(dec!(899), dec!(1000)),
        EtatJauge::Ok,
        "89,9 %"
    );
    assert_eq!(
        EtatJauge::of(dec!(22), dec!(22)),
        EtatJauge::Alerte,
        "100 % pile n'est pas encore un dépassement"
    );
    assert_eq!(
        EtatJauge::of(dec!(5), dec!(0)),
        EtatJauge::Depassement,
        "plafond nul"
    );
    assert_eq!(EtatJauge::of(dec!(0), dec!(0)), EtatJauge::Ok);
}

// spec: consulter-tableau-de-bord/Jauges de plafond à trois états/Remplissage borné
#[test]
fn fraction_de_jauge_plafonnee_a_un() {
    // Au-delà du plafond, la barre ne déborde pas : elle vaut 1, et l'état
    // reste « dépassement ».
    assert_eq!(
        EtatJauge::Depassement.fraction(dec!(23), dec!(22)),
        1.0,
        "23 000 sur 22 950"
    );
    assert_eq!(
        EtatJauge::Depassement.fraction(dec!(22951), dec!(22950)),
        1.0
    );
    assert_eq!(
        EtatJauge::Depassement.fraction(dec!(22), dec!(22)),
        1.0,
        "au plafond pile"
    );
    assert_eq!(
        EtatJauge::of(dec!(22951), dec!(22950)),
        EtatJauge::Depassement
    );

    // Cas dégénérés : plafond nul sans solde, et solde nul.
    assert_eq!(EtatJauge::Ok.fraction(dec!(5), dec!(0)), 1.0, "plafond nul");
    assert_eq!(EtatJauge::Ok.fraction(dec!(0), dec!(0)), 0.0);
    assert_eq!(EtatJauge::Ok.fraction(dec!(0), dec!(100)), 0.0);

    // Remplissage ordinaire, pour situer la borne.
    assert_eq!(EtatJauge::Alerte.fraction(dec!(9), dec!(10)), 0.9);
}

// spec: consulter-tableau-de-bord/Budget vs réel du mois courant/Poste en dépassement
#[test]
fn budget_du_mois_courant_present_et_trie() {
    let Some(data) = donnees() else { return };
    let bord = &data.tableau_de_bord;

    assert_eq!(bord.budget_mois_label, "2026-03");
    assert!(!bord.budget_mois.is_empty(), "le budget 2026 est chargé");

    // Valeurs croisées avec `rledger report budget --from 2026-03-01
    // --to 2026-04-01 --children` : Courses réel de MARS = 309.85 (le
    // 833.05 de `balances` est le cumul depuis janvier).
    let courses = bord
        .budget_mois
        .iter()
        .find(|p| p.compte == "Expenses:Alimentation:Courses")
        .expect("ligne Courses");
    assert_eq!(courses.budgete, dec!(850.00));
    assert_eq!(courses.reel, dec!(309.85));

    // Vacances mars : directive du 2026-03-01 (640.00) en force, dépensée.
    let vacances = bord
        .budget_mois
        .iter()
        .find(|p| p.compte == "Expenses:Vacances")
        .expect("ligne Vacances");
    assert_eq!(vacances.budgete, dec!(640.00));
    assert_eq!(vacances.reel, dec!(640.00));

    // Tri : sur-budget d'abord (préfixe), puis écart croissant.
    // Invariant : après la première ligne NON dépassée, plus aucun dépassement.
    let sur_budget_en_premier = bord
        .budget_mois
        .iter()
        .position(|p| p.reel <= p.budgete)
        .is_none_or(|premier_non_sur_budget| {
            bord.budget_mois[premier_non_sur_budget..]
                .iter()
                .all(|p| p.reel <= p.budgete)
        });
    assert!(sur_budget_en_premier, "les dépassements sont en tête");
    let habillement = bord
        .budget_mois
        .iter()
        .find(|p| p.compte == "Expenses:Habillement")
        .expect("ligne Habillement");
    assert!(habillement.reel > habillement.budgete, "dépassé en mars");
}

#[test]
fn courbe_epargne_mensuelle_exacte() {
    let Some(data) = donnees() else { return };
    let courbe = &data.tableau_de_bord.courbe;

    // De janvier 2025 (mois de l'ouverture) à mars 2026 (dernier mois).
    let etiquettes: Vec<&str> = courbe.iter().map(|(m, _)| m.as_str()).collect();
    assert_eq!(etiquettes.first(), Some(&"2025-01"), "mois de l'ouverture");
    assert_eq!(
        etiquettes.last(),
        Some(&"2026-03"),
        "dernier mois transactionné"
    );
    assert_eq!(etiquettes.len(), 15, "un point par mois, sans trou");

    // Fin janvier 2025 : les soldes d'ouverture (CC + LivretA + LDD + PEE + AssuranceVie).
    let janvier = courbe
        .iter()
        .find(|(m, _)| m == "2025-01")
        .expect("point janvier 2025");
    assert_eq!(
        janvier.1,
        dec!(2845.23) + dec!(18450.12) + dec!(9870.55) + dec!(12000) + dec!(45000)
    );
    // Fin décembre 2025 : après intérêts (CC + LivretA + LDD + PEE + AssuranceVie).
    let decembre = courbe
        .iter()
        .find(|(m, _)| m == "2025-12")
        .expect("point décembre 2025");
    assert_eq!(
        decembre.1,
        dec!(2845.23) + dec!(19002.49) + dec!(10166.99) + dec!(12000) + dec!(45000)
    );
    // Fin mars 2026 = état final.
    assert_eq!(
        courbe.last().expect("point final").1,
        dec!(6877.39) + dec!(19602.49) + dec!(10466.99) + dec!(12000) + dec!(45000)
    );
}

#[test]
fn journal_complet_avec_sources_et_montants() {
    let Some(data) = donnees() else { return };
    let lignes = &data.journal.lignes;

    // Toutes les transactions du ledger (3 mois + ouverture/intérêts).
    assert!(lignes.len() > 30, "journal non vide : {}", lignes.len());

    // Trié par date croissante (ordre du ledger).
    for paire in lignes.windows(2) {
        assert!(paire[0].date <= paire[1].date, "dates non décroissantes");
    }

    // Chaque ligne a des postings, un montant principal, une source.
    for ligne in lignes {
        assert!(!ligne.lignes_posting.is_empty());
        assert!(ligne.montant.is_some(), "montant principal calculé");
        assert!(ligne.ligne > 0, "localisation fichier:ligne");
    }

    // La transaction en attente (flag '!') est repérable.
    let en_attente = lignes.iter().find(|l| l.flag == '!');
    assert!(en_attente.is_some(), "le ledger échantillon en a une");

    // Une ligne concrète : le loyer de janvier.
    let loyer = lignes
        .iter()
        .find(|l| l.libelle.contains("Loyer"))
        .expect("transaction loyer");
    assert!(
        loyer
            .lignes_posting
            .iter()
            .any(|p| p.compte == "Expenses:Logement:Loyer-Credit"),
        "posting loyer présent"
    );
    assert!(
        loyer
            .lignes_posting
            .iter()
            .any(|p| p.compte == "Assets:Banque:CompteCourant"),
        "contrepartie CC présente"
    );
    assert!(
        loyer.categories.contains("Expenses:"),
        "catégories calculées"
    );
}

#[test]
fn erreurs_de_validation_propagees() {
    let Some(data) = donnees() else { return };
    assert!(data.erreurs.is_empty(), "ledger échantillon valide");
}

// spec: consulter-tableau-de-bord/Patrimoine net/Equity d'ouverture
#[test]
fn equity_d_ouverture_entre_pas_dans_le_patrimoine_net() {
    // 1 000 € d'actifs contre −1 000 € d'Equity : si l'ouverture entrait dans
    // le calcul, le patrimoine net tomberait à 0 au lieu de 1 000.
    let dossier = std::env::temp_dir().join(format!(
        "rpa-equity-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("horloge")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dossier).expect("scratch");
    let main = dossier.join("main.beancount");
    std::fs::write(
        &main,
        "2023-01-01 open Assets:Banque:CompteCourant\n\
         2023-01-01 open Equity:Soldes-Ouverture\n\
         \n\
         2023-01-01 * \"Ouverture\"\n\
         \x20 Assets:Banque:CompteCourant  1000.00 EUR\n\
         \x20 Equity:Soldes-Ouverture\n",
    )
    .expect("ledger synthétique");

    let snapshot = Snapshot::load(&main).expect("chargement");
    let aujourdhui: NaiveDate = "2023-01-31".parse().expect("date");
    let data = viewmodel::build(&snapshot, aujourdhui).expect("view-model");

    assert_eq!(
        data.tableau_de_bord.solde_cc,
        Some(dec!(1000)),
        "l'actif est bien là"
    );
    assert_eq!(
        data.tableau_de_bord.patrimoine_net,
        dec!(1000),
        "l'Equity d'ouverture ne s'annule pas contre les actifs"
    );

    let _ = std::fs::remove_dir_all(&dossier);
}

// spec: consulter-tableau-de-bord/Courbe du patrimoine/Historique long
#[test]
fn courbe_garde_les_24_derniers_points_d_un_historique_long() {
    // Historique de 30 mois : la courbe doit garder les 24 **derniers**, pas
    // les 24 d'une fenêtre arrêtée arbitrairement plus tôt.
    let dossier = std::env::temp_dir().join(format!(
        "rpa-courbe-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("horloge")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dossier).expect("scratch");
    let main = dossier.join("main.beancount");
    let mut texte = String::from(
        "2023-01-01 open Assets:Banque:CompteCourant\n\
         2023-01-01 open Expenses:Divers\n\
         2023-01-01 open Equity:Soldes-Ouverture\n\
         \n\
         2023-01-01 * \"Ouverture\"\n\
         \x20 Assets:Banque:CompteCourant  1000.00 EUR\n\
         \x20 Equity:Soldes-Ouverture\n",
    );
    let (mut annee, mut mois) = (2023, 1);
    for i in 0..30 {
        texte.push_str(&format!(
            "\n{annee:04}-{mois:02}-15 * \"Dépense {i}\"\n  Expenses:Divers  10.00 EUR\n  Assets:Banque:CompteCourant\n"
        ));
        if mois == 12 {
            annee += 1;
            mois = 1;
        } else {
            mois += 1;
        }
    }
    std::fs::write(&main, texte).expect("ledger synthétique");

    let snapshot = Snapshot::load(&main).expect("chargement");
    let aujourdhui: NaiveDate = "2025-06-30".parse().expect("date");
    let data = viewmodel::build(&snapshot, aujourdhui).expect("view-model");
    let courbe = &data.tableau_de_bord.courbe;

    assert_eq!(courbe.len(), 24, "24 points au plus");
    assert_eq!(
        courbe.first().map(|(m, _)| m.as_str()),
        Some("2023-07"),
        "la fenêtre commence 23 mois avant le dernier point"
    );
    assert_eq!(
        courbe.last().map(|(m, _)| m.as_str()),
        Some("2025-06"),
        "dernier mois transactionné"
    );

    let _ = std::fs::remove_dir_all(&dossier);
}
