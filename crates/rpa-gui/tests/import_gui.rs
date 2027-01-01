//! Écran Import : parseur de la sortie d'extraction, état de l'écran
//! (chargement, erreurs, sélection) et profils d'import.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use rpa_core::importer::ImporterProfile;
use rpa_gui::views::import::{self, Action};
use rpa_gui::worker::{LoadOutcome, TransactionImportee, parser_sortie_beancount};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

// ----------------------------------------------------------------- helpers ---

fn profil() -> ImporterProfile {
    ImporterProfile {
        name: "boursorama-csv".to_string(),
        r#type: "csv".to_string(),
        account: "Assets:Boursorama:Cheque".to_string(),
        currency: Some("EUR".to_string()),
        options: std::collections::HashMap::new(),
    }
}

fn transaction(date: &str, libelle: &str, montant: Decimal) -> TransactionImportee {
    TransactionImportee {
        date: date.parse().expect("date ISO"),
        flag: '*',
        tiers: Some("Marchand".to_string()),
        libelle: libelle.to_string(),
        tags: Vec::new(),
        liens: Vec::new(),
        postings: vec![
            (
                "Assets:Boursorama:Cheque".to_string(),
                -montant,
                "EUR".to_string(),
            ),
            (
                "Expenses:Alimentation:Courses".to_string(),
                montant,
                "EUR".to_string(),
            ),
        ],
        compte_cible: "Assets:Boursorama:Cheque".to_string(),
        devise: "EUR".to_string(),
        avertissements: Vec::new(),
    }
}

fn outcome_importe(transactions: Vec<TransactionImportee>, doublons: Vec<bool>) -> LoadOutcome {
    LoadOutcome::Importe {
        transactions,
        message: "2 transaction(s) extraite(s)".to_string(),
        avertissements: Vec::new(),
        doublons,
    }
}

fn touche(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// Rend l'écran Import dans un terminal de test et renvoie le tampon.
fn rendu(etat: &mut import::UiState) -> ratatui::buffer::Buffer {
    let backend = TestBackend::new(120, 24);
    let mut terminal = Terminal::new(backend).expect("terminal de test");
    terminal
        .draw(|f| {
            let area = f.size();
            import::render(f, etat, area);
        })
        .expect("rendu");
    terminal.backend().buffer().clone()
}

fn dossier_scratch(nom: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dossier =
        std::env::temp_dir().join(format!("rpa-import-gui-{nom}-{}-{seq}", std::process::id()));
    std::fs::create_dir_all(&dossier).expect("dossier scratch");
    dossier
}

// ----------------------------------------------------------------- parseur ---

// spec: importer-releve/Import de relevé/Posting élidé de la contrepartie
#[test]
fn posting_elide_conserve_la_contrepartie() {
    // Sortie réelle de `rledger extract` 0.25 : la contrepartie n'a pas de
    // montant.
    let sortie = concat!(
        "2026-04-10 * \"Supermarche\" \"CB SUPERMARCHE\"\n",
        "  Assets:Boursorama:Cheque   -4567 EUR\n",
        "  Expenses:Unknown\n",
    );
    let (transactions, _) = parser_sortie_beancount(sortie, &profil()).expect("parsing");
    assert_eq!(transactions.len(), 1);
    let t = &transactions[0];
    assert_eq!(
        t.postings.len(),
        2,
        "posting élidé conservé : {:?}",
        t.postings
    );
    assert_eq!(t.compte_contrepartie(), Some("Expenses:Unknown"));
    let contrepartie = t
        .postings
        .iter()
        .find(|(compte, _, _)| compte == "Expenses:Unknown")
        .expect("contrepartie");
    assert_eq!(contrepartie.1, dec!(4567), "opposé du montant réel");
    assert_eq!(contrepartie.2, "EUR");

    // Le brouillon reste équilibré et écrit ses deux postings.
    let brouillon = t.vers_brouillon();
    assert_eq!(brouillon.lignes.len(), 2);
    assert!(
        brouillon.erreurs().is_empty(),
        "erreurs de forme : {:?}",
        brouillon.erreurs()
    );
}

// spec: importer-releve/Import de relevé/Tiers et libellé séparés
#[test]
fn entete_deux_chaines_donne_tiers_et_libelle() {
    let sortie = concat!(
        "2026-04-10 * \"Supermarche\" \"CB SUPERMARCHE\"\n",
        "  Assets:Boursorama:Cheque   -45.67 EUR\n",
        "  Expenses:Unknown\n",
    );
    let (transactions, _) = parser_sortie_beancount(sortie, &profil()).expect("parsing");
    let t = &transactions[0];
    assert_eq!(t.tiers.as_deref(), Some("Supermarche"));
    assert_eq!(t.libelle, "CB SUPERMARCHE");
    assert!(!t.libelle.contains('"'), "guillemets retirés");

    // Une seule chaîne garde le repli « Tiers - Libellé ».
    let sortie = concat!(
        "2026-04-11 * \"Boulangerie - PAIN\"\n",
        "  Assets:Boursorama:Cheque   -2.50 EUR\n",
        "  Expenses:Unknown\n",
    );
    let (transactions, _) = parser_sortie_beancount(sortie, &profil()).expect("parsing");
    assert_eq!(transactions[0].tiers.as_deref(), Some("Boulangerie"));
    assert_eq!(transactions[0].libelle, "PAIN");
}

// spec: importer-releve/Liens du relevé conservés/Lien OFX conservé à l'écriture
#[test]
fn lien_ofx_conserve_jusqu_au_brouillon() {
    // `rledger extract` écrit le FITID OFX en lien sur l'en-tête.
    let sortie = concat!(
        "2026-04-14 * \"BOULANGERIE\" \"BOULANGERIE - CB BOULANGERIE\" ^ofx-CM-20260414-1\n",
        "  Assets:Boursorama:Cheque   -12.56 EUR\n",
        "  Expenses:Unknown\n",
    );
    let (transactions, _) = parser_sortie_beancount(sortie, &profil()).expect("parsing");
    let t = &transactions[0];
    assert_eq!(t.tiers.as_deref(), Some("BOULANGERIE"));
    assert_eq!(
        t.libelle, "BOULANGERIE - CB BOULANGERIE",
        "le lien ne doit pas fuir dans le libellé"
    );
    assert_eq!(t.liens, vec!["ofx-CM-20260414-1".to_string()]);

    // Le brouillon stocke le nom du lien, sans préfixe (`^` facultatif).
    let brouillon = t.vers_brouillon();
    assert_eq!(brouillon.liens, "ofx-CM-20260414-1");
    let transaction = brouillon.vers_transaction().expect("transaction valide");
    assert!(
        transaction
            .links()
            .iter()
            .any(|lien| lien.as_str() == "ofx-CM-20260414-1"),
        "lien écrit dans la transaction : {:?}",
        transaction.links()
    );
}

// spec: importer-releve/Import de relevé/Guillemet dans le nom du marchand
#[test]
fn guillemet_du_marchand_conserve_dans_tiers_et_libelle() {
    // Guillemets échappés, comme `rledger` les écrit pour un marchand nommé
    // `BOUTIQUE "DU COIN"` : la chaîne garde ses guillemets, le `^` qu'elle
    // contient reste du texte et seul le lien hors chaîne est retenu.
    let sortie = concat!(
        "2026-04-21 * \"TIERS \\\"DIT\\\"\" \"CB \\\"SPECIAL\\\" ^PASUNLIEN\" ^ofx-CM-20260421-1\n",
        "  Assets:Boursorama:Cheque   -7.00 EUR\n",
        "  Expenses:Unknown\n",
    );
    let (transactions, _) = parser_sortie_beancount(sortie, &profil()).expect("parsing");
    let t = &transactions[0];
    assert_eq!(t.tiers.as_deref(), Some("TIERS \"DIT\""));
    assert_eq!(t.libelle, "CB \"SPECIAL\" ^PASUNLIEN");
    assert_eq!(t.liens, vec!["ofx-CM-20260421-1".to_string()]);
}

// Hors spec, garde-fou du parseur : `rledger` sérialise un AST et referme
// toujours ses chaînes, donc une chaîne ouverte ne vient que d'une sortie
// corrompue. Le parseur garde alors le texte lu comme libellé plutôt que
// d'inventer un lien.
#[test]
fn entete_chaine_non_refermee_garde_le_libelle() {
    let sortie = concat!(
        "2026-04-22 * \"LIBELLE INCOMPLET\n",
        "  Assets:Boursorama:Cheque   -8.00 EUR\n",
        "  Expenses:Unknown\n",
    );
    let (transactions, _) = parser_sortie_beancount(sortie, &profil()).expect("parsing");
    let t = &transactions[0];
    assert_eq!(t.tiers, None);
    assert_eq!(t.libelle, "LIBELLE INCOMPLET");
    assert!(t.liens.is_empty(), "aucun lien dans une chaîne ouverte");
}

// ------------------------------------------------------------ état écran ---

// spec: importer-releve/État de l'écran Import/Refus d'extraction affiché
#[test]
fn refus_extraction_quitte_le_chargement() {
    let mut etat = import::UiState {
        en_chargement: true,
        profils_charges: true,
        ..Default::default()
    };
    etat.traiter_outcome(&LoadOutcome::Refuse(
        "rledger extract a échoué : moteur absent".to_string(),
    ));
    assert!(!etat.en_chargement, "l'onglet redevient utilisable");
    assert!(
        etat.derniere_erreur
            .as_deref()
            .is_some_and(|motif| motif.contains("moteur absent")),
        "motif affiché : {:?}",
        etat.derniere_erreur
    );
    // Les raccourcis répondent de nouveau (pas besoin d'Échap).
    assert_eq!(
        etat.on_key(touche(KeyCode::Char('r'))),
        Action::RechargerProfils
    );
}

// spec: importer-releve/État de l'écran Import/Échec d'écriture affiché
#[test]
fn echec_ecriture_conserve_la_preview() {
    let mut etat = import::UiState {
        en_chargement: true,
        profils_charges: true,
        ..Default::default()
    };
    etat.preview = vec![transaction("2026-04-10", "CB SUPERMARCHE", dec!(45.67))];
    etat.incluses = vec![true];
    etat.traiter_outcome(&LoadOutcome::Echec("disque plein".to_string()));
    assert!(!etat.en_chargement);
    assert_eq!(etat.preview.len(), 1, "preview conservée");
    assert!(
        etat.derniere_erreur
            .as_deref()
            .is_some_and(|motif| motif.contains("disque plein"))
    );
}

// spec: importer-releve/État de l'écran Import/Aucun profil disponible
#[test]
fn import_sans_profil_est_refuse() {
    // Config trouvée mais sans aucun profil exploitable.
    let dossier = dossier_scratch("sans-profil");
    let config = dossier.join("importers.toml");
    std::fs::write(&config, "# aucun profil\n").expect("importers.toml vide");
    let mut etat = import::UiState {
        profils_charges: true,
        resolution: Some(rpa_core::importer::ResolutionImporters {
            chemin: Some(config),
            source: rpa_core::importer::SourceImporters::RacineLedger,
            avertissement: None,
        }),
        ..Default::default()
    };
    assert!(etat.profil_actuel().is_none());
    assert!(!etat.preparer_import(PathBuf::from("/tmp/releve.csv")));
    assert!(!etat.en_chargement, "pas de chargement sans profil");
    assert!(etat.fichier_source.is_none());
    assert!(
        etat.derniere_erreur
            .as_deref()
            .is_some_and(|motif| motif.contains("aucun profil")),
        "motif : {:?}",
        etat.derniere_erreur
    );
    let _ = std::fs::remove_dir_all(&dossier);
}

// spec: importer-releve/État de l'écran Import/Sélection stable après défilement
#[test]
fn selection_affichee_suit_le_defilement() {
    let mut etat = import::UiState {
        profils_charges: true,
        ..Default::default()
    };
    etat.preview = (0..12)
        .map(|i| transaction("2026-04-10", &format!("LIGNE {i:02}"), dec!(1)))
        .collect();
    etat.incluses = vec![true; 12];
    etat.table_state.select(Some(5));
    etat.defilement = 3;

    let tampon = rendu(&mut etat);

    // Retrouvons les lignes par leur contenu plutôt que par des coordonnées
    // figées : la géométrie du tableau dépend du layout de l'écran.
    let ligne_texte = |y: u16| -> String {
        (0..tampon.area.width)
            .map(|x| tampon.get(x, y).symbol())
            .collect()
    };
    // Sélection globale 5 avec défilement 3 : la ligne « LIGNE 05 » est
    // affichée et surlignée.
    let y_selection = (0..tampon.area.height)
        .find(|&y| ligne_texte(y).contains("LIGNE 05"))
        .expect("la ligne sélectionnée est rendue");
    assert_eq!(
        tampon.get(2, y_selection).bg,
        Color::Blue,
        "la ligne surlignée est la ligne sélectionnée"
    );
    // La 6e ligne affichée (globale 8) n'est pas surlignée.
    let y_autre = (0..tampon.area.height)
        .find(|&y| ligne_texte(y).contains("LIGNE 08"))
        .expect("une autre ligne est rendue");
    assert_ne!(
        tampon.get(2, y_autre).bg,
        Color::Blue,
        "aucune autre ligne n'est surlignée"
    );
}

// spec: importer-releve/État de l'écran Import/Sélection stable après défilement
#[test]
fn espace_agit_sur_la_ligne_surlignee_apres_defilement() {
    let mut etat = import::UiState {
        profils_charges: true,
        ..Default::default()
    };
    etat.preview = (0..12)
        .map(|i| transaction("2026-04-10", &format!("LIGNE {i:02}"), dec!(1)))
        .collect();
    etat.incluses = vec![true; 12];
    etat.table_state.select(Some(5));
    etat.defilement = 3;
    let _ = rendu(&mut etat);

    etat.on_key(touche(KeyCode::Char(' ')));
    assert!(!etat.est_incluse(5), "la ligne sélectionnée est basculée");
    assert!(etat.est_incluse(4) && etat.est_incluse(6));
}

// spec: importer-releve/Détection des doublons/Réimport du même relevé
#[test]
fn reimport_decoche_les_doublons() {
    let mut etat = import::UiState {
        profils_charges: true,
        ..Default::default()
    };
    etat.traiter_outcome(&outcome_importe(
        vec![
            transaction("2026-04-10", "CB SUPERMARCHE", dec!(45.67)),
            transaction("2026-04-11", "CB PHARMACIE", dec!(12.00)),
        ],
        vec![false, true],
    ));
    assert_eq!(etat.nb_incluses(), 1);
    assert!(etat.est_doublon(1));
    assert!(!etat.est_doublon(0));
}

#[test]
fn profils_relus_une_seule_fois() {
    let dossier = dossier_scratch("profils");
    let main = dossier.join("main.beancount");
    std::fs::write(&main, "option \"operating_currency\" \"EUR\"\n").expect("main.beancount");
    let importers = dossier.join("importers.toml");
    std::fs::write(
        &importers,
        "[[importers]]\nname = \"seul\"\ntype = \"csv\"\naccount = \"Assets:Test\"\n",
    )
    .expect("importers.toml");

    let mut etat = import::UiState::default();
    etat.charger_profils(&main);
    assert_eq!(etat.profils.len(), 1);
    assert!(etat.profils_charges);

    // Fichier modifié après coup : le rendu ne le relit plus (touche 'r').
    std::fs::write(
        &importers,
        concat!(
            "[[importers]]\nname = \"un\"\ntype = \"csv\"\naccount = \"Assets:Un\"\n\n",
            "[[importers]]\nname = \"deux\"\ntype = \"csv\"\naccount = \"Assets:Deux\"\n",
        ),
    )
    .expect("importers.toml modifié");
    etat.en_chargement = false;
    let _ = rendu(&mut etat);
    assert_eq!(etat.profils.len(), 1, "profils non relus au rendu");

    // Rechargement explicite : les deux profils apparaissent.
    etat.charger_profils(&main);
    assert_eq!(etat.profils.len(), 2);

    let _ = std::fs::remove_dir_all(&dossier);
}
