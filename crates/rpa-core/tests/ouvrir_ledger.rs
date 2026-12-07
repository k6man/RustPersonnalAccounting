//! Scénarios `ouvrir-ledger` portés par le chargement d'un ledger scratch :
//! include manquant, erreur de validation et bornes de date des soldes.
//!
//! La résolution (chaîne de priorité, badge, surcharge) est couverte par les
//! tests unitaires de `rpa_core::resolution` ; les soldes et les plafonds par
//! `tests/golden.rs`. Ici, seuls les cas qui exigent un `main.beancount`
//! délibérément cassé.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rpa_core::{CoreError, Snapshot, Through};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Écrit un `main.beancount` minimal dans un répertoire temporaire dédié.
fn scratch(nom: &str, contenu: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "rpa-ouvrir-{nom}-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("scratch ouvrir-ledger");
    let main = dir.join("main.beancount");
    std::fs::write(&main, contenu).expect("écriture du main.beancount scratch");
    main
}

fn nettoyer(main: &Path) {
    if let Some(dir) = main.parent() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

// spec: ouvrir-ledger/Chargement complet et immuable/Include manquant
#[test]
fn include_manquant_charge_avec_e0001() {
    let main = scratch("include", "include \"absent.beancount\"\n");
    let snapshot = Snapshot::load(&main).expect("le chargement aboutit malgré l'include manquant");
    assert!(
        !snapshot.is_valid(),
        "un include manquant rend le ledger invalide"
    );
    let codes: Vec<&str> = snapshot.errors().iter().map(|e| e.code.as_str()).collect();
    assert!(codes.contains(&"E0001"), "codes observés : {codes:?}");
    nettoyer(&main);
}

// spec: ouvrir-ledger/Chargement complet et immuable/Ledger avec erreur de validation
#[test]
fn ledger_avec_erreur_de_validation_reste_consultable() {
    // Chaîne brute : l'indentation des postings est significative, une
    // continuation `\` en fin de ligne la supprimerait.
    let main = scratch(
        "validation",
        r#"option "operating_currency" "EUR"
2026-01-01 open Assets:Banque:CompteCourant
2026-01-01 open Income:Unknown
2026-01-02 * "Salaire"
  Assets:Banque:CompteCourant  100.00 EUR
  Income:Unknown              -100.00 EUR
2026-01-03 balance Assets:Banque:CompteCourant 999.00 EUR
"#,
    );
    let snapshot = Snapshot::load(&main).expect("le ledger se charge malgré l'assertion fausse");
    assert_eq!(
        snapshot.last_transaction_date().map(|d| d.to_string()),
        Some("2026-01-02".to_string()),
        "les transactions sont lues : la panne est une validation, pas un parse"
    );
    assert!(
        !snapshot.is_valid(),
        "l'assertion fausse rend le ledger invalide"
    );
    assert!(
        !snapshot.errors().is_empty(),
        "les erreurs restent consultables après un chargement réussi"
    );
    nettoyer(&main);
}

// spec: ouvrir-ledger/Localisation des directives/Index périmé après rechargement
#[test]
fn index_perime_rend_no_source_sans_toucher_au_fichier() {
    let main = scratch(
        "index-perime",
        r#"option "operating_currency" "EUR"
2026-01-01 open Assets:Banque:CompteCourant EUR
2026-01-01 open Income:Unknown EUR
2026-01-02 * "Salaire"
  Assets:Banque:CompteCourant  100.00 EUR
  Income:Unknown              -100.00 EUR
"#,
    );
    let snapshot = Snapshot::load(&main).expect("chargement");
    let perime = snapshot.entries().len();

    let erreur = snapshot
        .source_of(perime)
        .expect_err("un index absent du Snapshot n'a pas de source");
    assert!(
        matches!(&erreur, CoreError::NoSource(index) if *index == perime),
        "l'erreur nomme l'index demandé : {erreur:?}"
    );
    assert_eq!(
        erreur.to_string(),
        format!("directive sans localisation source (index {perime})"),
        "message explicite pour l'utilisateur"
    );

    // Une écriture qui viserait cet index échoue avant de toucher au fichier.
    let avant = std::fs::read(&main).expect("lecture avant écriture");
    let refus = rpa_core::writer::remove_transaction(&snapshot, perime)
        .expect_err("retirer une directive qui n'existe plus doit échouer");
    assert_eq!(
        refus.to_string(),
        erreur.to_string(),
        "même refus explicite"
    );
    assert_eq!(
        std::fs::read(&main).expect("lecture après écriture"),
        avant,
        "aucun octet du ledger ne bouge sur un index périmé"
    );
    nettoyer(&main);
}

// spec: ouvrir-ledger/Soldes à une échelle de date/Solde en début de journée
#[test]
fn solde_debut_de_journee_exclut_le_jour_meme() {
    // Le ledger d'exemple n'a pas de transaction le jour du contrôle : sans ce
    // cas, StartOfDay et EndOfDay rendraient le même résultat et le test
    // passerait avec une sémantique inversée.
    let main = scratch(
        "debut-journee",
        r#"option "operating_currency" "EUR"
2026-01-01 open Assets:Banque:CompteCourant EUR
2026-01-01 open Income:Unknown EUR
2026-01-02 * "Salaire"
  Assets:Banque:CompteCourant  100.00 EUR
  Income:Unknown              -100.00 EUR
"#,
    );
    let snapshot = Snapshot::load(&main).expect("chargement");
    let jour = "2026-01-02".parse().expect("date ISO");
    let solde = |through| {
        snapshot
            .balances_at(jour, through)
            .expect("soldes")
            .iter()
            .find(|b| b.account == "Assets:Banque:CompteCourant")
            .and_then(|b| b.amounts.get("EUR").copied())
            .unwrap_or_default()
    };
    assert_eq!(
        solde(Through::StartOfDay),
        Decimal::ZERO,
        "à 00:00 du 2026-01-02, la transaction du jour n'est pas comptée"
    );
    assert_eq!(
        solde(Through::EndOfDay),
        dec!(100.00),
        "en fin de journée, elle l'est"
    );
    nettoyer(&main);
}
