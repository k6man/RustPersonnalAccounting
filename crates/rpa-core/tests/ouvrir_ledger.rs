//! Scénarios `ouvrir-ledger` portés par le chargement d'un ledger scratch :
//! include manquant, erreur de validation et localisation d'une directive.
//!
//! La résolution (chaîne de priorité, badge, surcharge) est couverte par les
//! tests unitaires de `rpa_core::resolution` ; les soldes et les plafonds par
//! `tests/golden.rs`. Ici, seuls les cas qui exigent un `main.beancount`
//! délibérément cassé.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rpa_core::{CoreError, Snapshot};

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
    let main = scratch(
        "validation",
        "option \"operating_currency\" \"EUR\"\n\
         2026-01-01 open Assets:Banque:CompteCourant\n\
         2026-01-01 open Income:Unknown\n\
         2026-01-02 * \"Salaire\"\n\
           Assets:Banque:CompteCourant  100.00 EUR\n\
           Income:Unknown              -100.00 EUR\n\
         2026-01-03 balance Assets:Banque:CompteCourant 999.00 EUR\n",
    );
    let snapshot = Snapshot::load(&main).expect("le ledger se charge malgré l'assertion fausse");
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

// spec: ouvrir-ledger/Directives sourcées/Directive synthétisée
#[test]
fn directive_sans_source_rend_une_erreur_explicite() {
    let main = scratch("source", "option \"operating_currency\" \"EUR\"\n");
    let snapshot = Snapshot::load(&main).expect("chargement");
    // Une directive synthétisée n'occupe aucune entrée sourcée : la demande de
    // localisation en dehors des entrées rend `CoreError::NoSource`, le même
    // chemin d'erreur explicite que pour un index sans source map.
    let erreur = snapshot
        .source_of(usize::MAX)
        .expect_err("aucune source pour cet index");
    assert!(
        matches!(erreur, CoreError::NoSource(_)),
        "erreur obtenue : {erreur:?}"
    );
    assert!(
        erreur.to_string().contains("sans localisation source"),
        "message explicite attendu : {erreur}"
    );
    nettoyer(&main);
}
