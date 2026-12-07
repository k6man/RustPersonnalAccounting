//! Tests du brouillon de saisie (pur) : parsing, équilibrage, erreurs,
//! pré-remplissage depuis le journal, autocomplétion.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use rustledger_core::NaiveDate;

use rpa_gui::saisie::{
    Brouillon, LigneBrouillon, completer_comptes, completer_payees, depuis_ligne, parse_montant,
    parse_symboles,
};
use rpa_gui::viewmodel::{InfoCompte, LigneJournal};

fn brouillon_complet() -> Brouillon {
    Brouillon {
        date: "2026-04-10".to_string(),
        flag: '*',
        tiers: "Carrefour City".to_string(),
        libelle: "Courses de la semaine".to_string(),
        tags: "#courses #weekend".to_string(),
        liens: "^course-042".to_string(),
        lignes: vec![
            LigneBrouillon {
                compte: "Expenses:Alimentation:Courses".to_string(),
                montant: "25.00".to_string(),
            },
            LigneBrouillon {
                compte: "Assets:Banque:CompteCourant".to_string(),
                montant: String::new(), // équilibrage
            },
        ],
        ..Brouillon::default()
    }
}

// spec: saisir-transaction/Montants et devises/Montant sans devise
#[test]
fn parse_montant_devises_et_virgule() {
    assert_eq!(parse_montant("38.42"), Ok((dec!(38.42), "EUR".to_string())));
    assert_eq!(parse_montant("38,42"), Ok((dec!(38.42), "EUR".to_string())));
    assert_eq!(parse_montant("10 USD"), Ok((dec!(10), "USD".to_string())));
    assert_eq!(parse_montant("10 usd"), Ok((dec!(10), "USD".to_string())));
    assert!(parse_montant("").is_err());
    assert!(parse_montant("abc").is_err());
    assert!(parse_montant("10 123").is_err(), "devise numérique refusée");
    assert!(parse_montant("-5.20").is_ok(), "montant négatif permis");
}

// spec: saisir-transaction/Montants et devises/Devise non gérée refusée
#[test]
fn brouillon_refuse_une_devise_autre_que_l_euro() {
    let mut brouillon = brouillon_complet();
    brouillon.lignes[0].montant = "10 USD".to_string();
    let erreurs = brouillon.erreurs();
    assert!(
        erreurs.iter().any(|e| e.contains("devise non gérée : USD")),
        "devise nommée dans le motif : {erreurs:?}"
    );
    assert!(
        brouillon.vers_transaction().is_err(),
        "aucune écriture en devise étrangère"
    );
}

#[test]
fn parse_symboles_tolere_labsence_de_prefixe() {
    assert_eq!(
        parse_symboles("#courses  #weekend", '#'),
        vec!["courses", "weekend"]
    );
    assert_eq!(
        parse_symboles("courses doublon doublon", '#'),
        vec!["courses", "doublon"]
    );
    assert_eq!(parse_symboles("^facture-042", '^'), vec!["facture-042"]);
    assert!(parse_symboles("  #  ", '#').is_empty());
}

// spec: saisir-transaction/Ligne d'équilibrage explicite/Une ligne vide
// spec: saisir-transaction/Tags et liens/Saisie de tags
#[test]
fn brouillon_valide_se_convertit_en_transaction_equilibree() {
    let transaction = brouillon_complet().vers_transaction().expect("valide");
    assert_eq!(transaction.date.to_string(), "2026-04-10");
    assert_eq!(transaction.flag, '*');
    assert_eq!(
        transaction.payee.as_ref().map(|p| p.as_str().to_string()),
        Some("Carrefour City".to_string())
    );
    assert_eq!(transaction.narration.as_str(), "Courses de la semaine");
    assert_eq!(
        transaction
            .tags()
            .iter()
            .map(|t| t.as_str())
            .collect::<Vec<_>>(),
        vec!["courses", "weekend"]
    );
    assert_eq!(
        transaction
            .links()
            .iter()
            .map(|l| l.as_str())
            .collect::<Vec<_>>(),
        vec!["course-042"]
    );
    // Deux postings, contrepartie explicite = −25.00.
    assert_eq!(transaction.postings.len(), 2);
    let contrepartie = &transaction.postings[1].value;
    match &contrepartie.units {
        Some(rustledger_core::IncompleteAmount::Complete(montant)) => {
            assert_eq!(montant.number, dec!(-25.00));
            assert_eq!(montant.currency.as_str(), "EUR");
        }
        autre => panic!("montant explicite attendu : {autre:?}"),
    }
    // Équilibrée (booking moteur ne doit rien avoir à interpoler).
    let total: Decimal = transaction
        .postings
        .iter()
        .filter_map(|p| match &p.value.units {
            Some(rustledger_core::IncompleteAmount::Complete(a)) => Some(a.number),
            _ => None,
        })
        .sum();
    assert_eq!(total, Decimal::ZERO);
}

#[test]
fn brouillon_erreurs_forme() {
    let mut brouillon = brouillon_complet();
    brouillon.date = "10/04/2026".to_string();
    brouillon.libelle = String::new();
    assert_eq!(
        brouillon.erreurs(),
        vec![
            "date invalide (attendu AAAA-MM-JJ)".to_string(),
            "libellé obligatoire".to_string(),
        ]
    );
}

// spec: saisir-transaction/Validation de forme/Aucun montant saisi
#[test]
fn brouillon_refuse_comptes_sans_aucun_montant() {
    // Tous les comptes renseignés mais aucun montant : aucun posting n'est
    // produit, le moteur accepterait une transaction vide — on la refuse.
    let mut brouillon = brouillon_complet();
    brouillon.lignes = vec![LigneBrouillon {
        compte: "Expenses:Divers".to_string(),
        montant: String::new(),
    }];
    assert_eq!(brouillon.erreurs(), vec!["au moins un montant".to_string()]);
    assert!(brouillon.vers_transaction().is_err());

    // Deux lignes d'équilibrage restent aussi refusées (une seule permise).
    brouillon.lignes.push(LigneBrouillon {
        compte: "Assets:Banque:CompteCourant".to_string(),
        montant: String::new(),
    });
    let erreurs = brouillon.erreurs();
    assert!(
        erreurs.iter().any(|e| e.contains("au moins un montant")),
        "{erreurs:?}"
    );
    assert!(
        erreurs.iter().any(|e| e.contains("une seule ligne")),
        "{erreurs:?}"
    );
}

// spec: saisir-transaction/Validation de forme/Brouillon déséquilibré
#[test]
fn brouillon_refuse_deux_lignes_elidees_et_desequilibre() {
    let mut brouillon = brouillon_complet();
    brouillon.lignes.push(LigneBrouillon {
        compte: "Assets:Epargne:LivretA".to_string(),
        montant: String::new(),
    });
    assert!(
        brouillon
            .erreurs()
            .iter()
            .any(|e| e.contains("une seule ligne")),
        "{:?}",
        brouillon.erreurs()
    );

    let mut brouillon = brouillon_complet();
    brouillon.lignes[1].montant = "-20.00".to_string(); // plus d'équilibrage
    let erreurs = brouillon.erreurs();
    assert!(
        erreurs
            .iter()
            .any(|e| e.contains("déséquilibre") && e.contains("5.00 EUR")),
        "le reste par devise est indiqué : {erreurs:?}"
    );
}

// spec: saisir-transaction/Validation de forme/Ligne entièrement vide
#[test]
fn brouillon_ignore_une_ligne_entierement_vide() {
    let mut brouillon = brouillon_complet();
    brouillon.lignes.insert(0, LigneBrouillon::default());

    assert!(brouillon.erreurs().is_empty());
    let transaction = brouillon.vers_transaction().expect("ligne vide ignorée");
    assert_eq!(
        transaction.postings.len(),
        2,
        "seules les deux lignes renseignées produisent des postings"
    );
}

#[test]
fn brouillon_refuse_devises_melangees_avec_elidee() {
    let brouillon = Brouillon {
        date: "2026-04-10".to_string(),
        flag: '*',
        libelle: "Achat en devise".to_string(),
        lignes: vec![
            LigneBrouillon {
                compte: "Expenses:Divers".to_string(),
                montant: "10 USD".to_string(),
            },
            LigneBrouillon {
                compte: "Expenses:Divers".to_string(),
                montant: "5 EUR".to_string(),
            },
            LigneBrouillon {
                compte: "Assets:Banque:CompteCourant".to_string(),
                montant: String::new(),
            },
        ],
        ..Brouillon::default()
    };
    assert!(
        brouillon
            .erreurs()
            .iter()
            .any(|e| e.contains("devises mélangées")),
        "{:?}",
        brouillon.erreurs()
    );
}

#[test]
fn brouillon_refuse_les_devises_etrangeres() {
    // L'application n'accepte que l'euro : deux groupes équilibrés entre eux
    // sur des devises différentes restent refusés, et la devise est nommée.
    let brouillon = Brouillon {
        date: "2026-04-10".to_string(),
        flag: '*',
        libelle: "Change et frais".to_string(),
        lignes: vec![
            LigneBrouillon {
                compte: "Assets:CompteDevise".to_string(),
                montant: "90 USD".to_string(),
            },
            LigneBrouillon {
                compte: "Equity:Change".to_string(),
                montant: "-90 USD".to_string(),
            },
            LigneBrouillon {
                compte: "Assets:Banque:CompteCourant".to_string(),
                montant: "-10 EUR".to_string(),
            },
            LigneBrouillon {
                compte: "Expenses:Frais-Bancaires".to_string(),
                montant: "10 EUR".to_string(),
            },
        ],
        ..Brouillon::default()
    };
    let erreurs = brouillon.erreurs();
    assert!(
        erreurs.iter().any(|e| e.contains("devise non gérée : USD")),
        "devise étrangère refusée : {erreurs:?}"
    );
    assert!(
        brouillon.vers_transaction().is_err(),
        "aucune écriture en devise étrangère"
    );
}

#[test]
fn prefill_depuis_le_journal_round_trip() {
    let ligne = LigneJournal {
        index: 42,
        date: "2026-03-15".parse().unwrap(),
        flag: '!',
        tiers: Some("Boulangerie".to_string()),
        libelle: "Pain".to_string(),
        lignes_posting: vec![
            rpa_gui::viewmodel::PostingVue {
                compte: "Expenses:Alimentation:Restaurants".to_string(),
                montant: Some((dec!(3.20), "EUR".to_string())),
                prix: None,
                cout: None,
                ..Default::default()
            },
            rpa_gui::viewmodel::PostingVue {
                compte: "Assets:Banque:CompteCourant".to_string(),
                montant: None, // élidée dans le ledger
                prix: None,
                cout: None,
                ..Default::default()
            },
        ],
        categories: "Expenses:Alimentation:Restaurants".to_string(),
        tags: vec!["courses".to_string()],
        liens: vec!["pain-001".to_string()],
        fichier: "x.beancount".to_string(),
        ligne: 7,
        montant: Some(dec!(3.20)),
    };
    let brouillon = rpa_gui::saisie::depuis_ligne(&ligne);
    assert_eq!(brouillon.date, "2026-03-15");
    assert_eq!(brouillon.flag, '!');
    assert_eq!(brouillon.tiers, "Boulangerie");
    assert_eq!(brouillon.tags, "#courses");
    assert_eq!(brouillon.liens, "^pain-001");
    assert_eq!(
        brouillon.lignes[1].montant, "",
        "posting élidé → ligne d'équilibrage"
    );

    // Round-trip : la conversion retrouve les deux postings, l'élidée remplie.
    let transaction = brouillon.vers_transaction().expect("valide");
    assert_eq!(transaction.flag, '!');
    let total: Decimal = transaction
        .postings
        .iter()
        .filter_map(|p| match &p.value.units {
            Some(rustledger_core::IncompleteAmount::Complete(a)) => Some(a.number),
            _ => None,
        })
        .sum();
    assert_eq!(total, Decimal::ZERO, "contrepartie = −3.20");
}

fn plan() -> Vec<InfoCompte> {
    vec![
        InfoCompte {
            nom: "Assets:Banque:CompteCourant".to_string(),
            ouverture: "2025-01-01".parse().unwrap(),
            fermeture: None,
        },
        InfoCompte {
            nom: "Assets:Epargne:LivretA".to_string(),
            ouverture: "2025-01-01".parse().unwrap(),
            fermeture: None,
        },
        InfoCompte {
            nom: "Expenses:Alimentation:Courses".to_string(),
            ouverture: "2026-01-01".parse().unwrap(),
            fermeture: None,
        },
        // Fermé fin février : invisible pour une saisie en mars.
        InfoCompte {
            nom: "Expenses:Ancien".to_string(),
            ouverture: "2026-01-01".parse().unwrap(),
            fermeture: Some("2026-03-01".parse().unwrap()),
        },
    ]
}

#[test]
fn completion_comptes_filtre_par_ouverture_et_fermeture() {
    let date: NaiveDate = "2026-03-20".parse().unwrap();
    let tout = completer_comptes(&plan(), "", date, 50);
    assert_eq!(tout.len(), 3, "compte fermé exclu");
    assert!(!tout.iter().any(|c| c == "Expenses:Ancien"));

    // Une saisie avant l'ouverture de Courses : invisible.
    let avant: NaiveDate = "2025-12-01".parse().unwrap();
    let tout_avant = completer_comptes(&plan(), "", avant, 50);
    assert_eq!(tout_avant.len(), 2, "Courses pas encore ouverte");

    // Filtre par sous-chaîne, insensible à la casse, borné.
    let filtres = completer_comptes(&plan(), "alim", date, 50);
    assert_eq!(filtres, vec!["Expenses:Alimentation:Courses"]);
    let bornes = completer_comptes(&plan(), "", date, 2);
    assert_eq!(bornes.len(), 2);
}

#[test]
fn completion_payees_par_frequence() {
    let payees = vec![
        ("Carrefour".to_string(), 12),
        ("Boulangerie".to_string(), 8),
        ("Amazon".to_string(), 20),
    ];
    assert_eq!(
        completer_payees(&payees, "", 50),
        vec!["Amazon", "Carrefour", "Boulangerie"]
    );
    assert_eq!(completer_payees(&payees, "ca", 50), vec!["Carrefour"]);
    assert!(completer_payees(&payees, "zzz", 50).is_empty());
}

#[test]
fn empreinte_identifie_la_ligne() {
    // L'empreinte sert à relocaliser une transaction après rechargement ;
    // sa construction depuis une ligne de journal est couverte ici.
    let ligne = LigneJournal {
        index: 3,
        date: "2026-02-14".parse().unwrap(),
        flag: '*',
        tiers: None,
        libelle: "Retrait".to_string(),
        lignes_posting: vec![],
        categories: String::new(),
        tags: vec![],
        liens: vec![],
        fichier: "f.beancount".to_string(),
        ligne: 1,
        montant: None,
    };
    let empreinte = rpa_gui::saisie::Empreinte::de_ligne(&ligne);
    assert_eq!(empreinte.date.to_string(), "2026-02-14");
    assert_eq!(empreinte.tiers, None);
    assert_eq!(empreinte.libelle, "Retrait");
}

#[test]
fn edition_conserve_prix_et_cout() {
    // spec: saisir-transaction/Fidélité de l'édition/Prix et coût conservés
    use rustledger_core::{
        Amount, CostNumber, CostSpec, Currency, IncompleteAmount, PriceAnnotation,
    };

    use rpa_gui::viewmodel::PostingVue;

    let prix = PriceAnnotation::unit(Amount::new(dec!(1.10), "EUR"));
    let cout = CostSpec {
        number: Some(CostNumber::PerUnit { value: dec!(1.00) }),
        currency: Some(Currency::from("EUR")),
        ..CostSpec::default()
    };
    let ligne = LigneJournal {
        index: 0,
        date: "2026-04-10".parse().expect("date"),
        flag: '*',
        tiers: None,
        libelle: "Achat daté".to_string(),
        lignes_posting: vec![
            PostingVue {
                compte: "Expenses:Divers".to_string(),
                montant: Some((dec!(120.00), "EUR".to_string())),
                prix: Some(Box::new(prix.clone())),
                cout: None,
                ..Default::default()
            },
            PostingVue {
                compte: "Assets:Bank:Checking".to_string(),
                montant: Some((dec!(-120.00), "EUR".to_string())),
                prix: None,
                cout: Some(Box::new(cout.clone())),
                ..Default::default()
            },
        ],
        categories: String::new(),
        tags: Vec::new(),
        liens: Vec::new(),
        fichier: String::new(),
        ligne: 1,
        montant: Some(dec!(120.00)),
    };

    let brouillon = depuis_ligne(&ligne);
    assert_eq!(brouillon.lignes[0].montant, "120.00");

    let transaction = brouillon.vers_transaction().expect("conversion");
    let premier = &transaction.postings[0];
    assert_eq!(premier.value.price.as_deref(), Some(&prix));
    assert_eq!(transaction.postings[1].value.cost.as_deref(), Some(&cout));
    let IncompleteAmount::Complete(amount) = premier.value.units.as_ref().expect("unités") else {
        panic!("unités complètes attendues");
    };
    assert_eq!(amount.currency.as_str(), "EUR");
}

#[test]
fn edition_transaction_en_devise_refusee() {
    // spec: saisir-transaction/Fidélité de l'édition/Édition d'une transaction en devise
    use rpa_gui::viewmodel::PostingVue;

    let ligne = LigneJournal {
        index: 0,
        date: "2026-04-10".parse().expect("date"),
        flag: '*',
        tiers: None,
        libelle: "Achat en devise".to_string(),
        lignes_posting: vec![
            PostingVue {
                compte: "Expenses:Divers".to_string(),
                montant: Some((dec!(90.00), "USD".to_string())),
                ..PostingVue::default()
            },
            PostingVue {
                compte: "Assets:Bank:Checking".to_string(),
                montant: Some((dec!(-90.00), "USD".to_string())),
                ..PostingVue::default()
            },
        ],
        categories: String::new(),
        tags: Vec::new(),
        liens: Vec::new(),
        fichier: String::new(),
        ligne: 1,
        montant: Some(dec!(90.00)),
    };

    let brouillon = depuis_ligne(&ligne);
    assert_eq!(brouillon.lignes[0].montant, "90.00 USD");
    let erreurs = brouillon
        .vers_transaction()
        .expect_err("l'édition d'une transaction en devise est refusée");
    assert!(
        erreurs.iter().any(|e| e.contains("devise non gérée : USD")),
        "devise nommée dans le motif : {erreurs:?}"
    );
}

/// Une transaction annotée : métadonnée et commentaires sur le premier posting.
fn ligne_annotee() -> LigneJournal {
    use rustledger_core::{MetaMap, MetaValue, PostingComments};

    use rpa_gui::viewmodel::PostingVue;

    let mut meta = MetaMap::default();
    meta.insert(
        "idon".to_string(),
        MetaValue::String("2026-0001".to_string()),
    );
    let comments = PostingComments::from_parts(
        vec!["ligne precedente".to_string()],
        vec!["note de fin".to_string()],
    );
    LigneJournal {
        index: 0,
        date: "2026-04-10".parse().expect("date"),
        flag: '*',
        tiers: None,
        libelle: "Achat annote".to_string(),
        lignes_posting: vec![
            PostingVue {
                compte: "Expenses:Divers".to_string(),
                montant: Some((dec!(12.00), "EUR".to_string())),
                prix: None,
                cout: None,
                meta,
                comments,
            },
            PostingVue {
                compte: "Assets:Banque:CompteCourant".to_string(),
                montant: None,
                ..PostingVue::default()
            },
        ],
        categories: String::new(),
        tags: Vec::new(),
        liens: Vec::new(),
        fichier: String::new(),
        ligne: 1,
        montant: Some(dec!(12.00)),
    }
}

#[test]
fn edition_conserve_metadonnees_et_commentaires() {
    // spec: saisir-transaction/Fidélité de l'édition/Métadonnées et commentaires conservés
    use rustledger_core::MetaValue;

    let brouillon = depuis_ligne(&ligne_annotee());
    let transaction = brouillon.vers_transaction().expect("conversion");
    let premier = &transaction.postings[0].value;
    assert_eq!(
        premier.meta.get("idon"),
        Some(&MetaValue::String("2026-0001".to_string())),
        "métadonnée du posting conservée : {:?}",
        premier.meta
    );
    assert_eq!(
        premier.comments.leading(),
        ["ligne precedente".to_string()],
        "commentaire précédent conservé"
    );
    assert_eq!(
        premier.comments.trailing(),
        ["note de fin".to_string()],
        "commentaire de fin de ligne conservé"
    );
}

#[test]
fn edition_ligne_modifiee_ne_reprend_pas_les_annotations() {
    // spec: saisir-transaction/Fidélité de l'édition/Ligne modifiée sans héritage
    let mut brouillon = depuis_ligne(&ligne_annotee());
    brouillon.lignes[0].montant = "13.00".to_string();

    let transaction = brouillon.vers_transaction().expect("conversion");
    let premier = &transaction.postings[0].value;
    assert!(
        premier.meta.is_empty(),
        "métadonnée non rejouée : {:?}",
        premier.meta
    );
    assert!(premier.comments.is_empty(), "commentaires non rejoués");
    assert!(premier.price.is_none() && premier.cost.is_none());
}

// spec: saisir-transaction/Fidélité de l'édition/Ligne modifiée sans héritage
#[test]
fn suppression_de_ligne_ne_deplace_pas_les_annotations() {
    // Deux postings identiques (même compte, même montant) : après suppression
    // du premier, l'annotation du supprimé ne doit pas migrer sur le survivant.
    let mut ligne = ligne_annotee();
    ligne.lignes_posting.insert(
        1,
        rpa_gui::viewmodel::PostingVue {
            compte: "Expenses:Divers".to_string(),
            montant: Some((dec!(12.00), "EUR".to_string())),
            ..rpa_gui::viewmodel::PostingVue::default()
        },
    );

    let mut brouillon = depuis_ligne(&ligne);
    brouillon.supprimer_ligne(0);
    assert_eq!(
        brouillon.origines.len(),
        brouillon.lignes.len(),
        "les origines restent alignées sur les lignes"
    );

    let transaction = brouillon.vers_transaction().expect("conversion");
    let survivant = &transaction.postings[0].value;
    assert!(
        survivant.meta.is_empty(),
        "annotation du posting supprimé non migrée : {:?}",
        survivant.meta
    );
    assert!(
        survivant.comments.is_empty(),
        "commentaire du posting supprimé non migré"
    );
}
