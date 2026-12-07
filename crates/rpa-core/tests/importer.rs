//! Configuration `importers.toml` : options typées, diagnostic d'une
//! configuration illisible et compatibilité du fichier d'exemple avec le
//! moteur d'extraction épinglé (`rledger` 0.25).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rpa_core::Snapshot;
use rpa_core::importer::{ImportersConfig, charger_importers_pour_ledger};

/// Dossier scratch propre au test (jamais `examples/ledger/`).
fn dossier_scratch(nom: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dossier =
        std::env::temp_dir().join(format!("rpa-importers-{nom}-{}-{seq}", std::process::id()));
    std::fs::create_dir_all(&dossier).expect("dossier scratch");
    dossier
}

fn nettoyer(dossier: &Path) {
    let _ = std::fs::remove_dir_all(dossier);
}

// spec: importer-releve/Configuration d'import typée/Options booléennes et numériques
#[test]
fn options_booleennes_et_numeriques_sont_chargees() {
    let dossier = dossier_scratch("typees");
    let chemin = dossier.join("importers.toml");
    std::fs::write(
        &chemin,
        r#"
[[importers]]
name = "csv-type"
type = "csv"
account = "Assets:Test"
currency = "EUR"
skip_rows = 0
skip_header = false
mappings = []
"#,
    )
    .expect("écriture importers.toml");

    let config = ImportersConfig::charger(Some(&chemin));
    assert_eq!(config.importers.len(), 1, "le profil typé est conservé");
    let profil = &config.importers[0];
    assert_eq!(profil.name, "csv-type");
    assert_eq!(
        profil.option("skip_rows").and_then(toml::Value::as_integer),
        Some(0)
    );
    assert_eq!(
        profil.option("skip_header").and_then(toml::Value::as_bool),
        Some(false)
    );
    assert!(
        profil
            .option("mappings")
            .and_then(toml::Value::as_array)
            .is_some_and(Vec::is_empty)
    );
    nettoyer(&dossier);
}

// spec: importer-releve/Configuration d'import typée/Configuration illisible
#[test]
fn configuration_illisible_est_signalee() {
    let dossier = dossier_scratch("illisible");
    let main = dossier.join("main.beancount");
    std::fs::write(&main, "option \"operating_currency\" \"EUR\"\n").expect("main.beancount");
    std::fs::write(
        dossier.join("importers.toml"),
        "[[importers]]\nname = 3\ntype = \"csv\"\n",
    )
    .expect("importers.toml invalide");

    let (config, resolution) = charger_importers_pour_ledger(&main);
    assert!(config.importers.is_empty());
    let motif = resolution.avertissement.expect("motif exposé");
    assert!(motif.contains("illisible"), "motif = {motif}");
    assert!(motif.contains("importers.toml"), "motif = {motif}");
    nettoyer(&dossier);
}

// spec: importer-releve/Configuration d'import typée/Fichier d'exemple accepté par le moteur
#[test]
fn exemple_accepte_par_le_moteur() {
    let chemin =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/ledger/importers.toml");
    assert!(chemin.exists(), "exemple livré : {}", chemin.display());

    // Le modèle du projet charge les neuf profils, quels que soient leurs
    // types d'options.
    let config = ImportersConfig::charger(Some(&chemin));
    assert_eq!(config.importers.len(), 9, "profils de l'exemple");

    // Le moteur épinglé accepte le fichier tel quel.
    let sortie = std::process::Command::new("rledger")
        .arg("extract")
        .arg("--config")
        .arg(&chemin)
        .arg("--list-importers")
        .output();
    let Ok(sortie) = sortie else {
        eprintln!("rledger absent → vérification moteur ignorée");
        return;
    };
    assert!(
        sortie.status.success(),
        "rledger refuse l'exemple : {}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let stdout = String::from_utf8_lossy(&sortie.stdout);
    for nom in [
        "credit-mutuel-csv",
        "boursorama-csv",
        "lcl-csv",
        "bnp-csv",
        "generic-euro-csv",
        "generic-alt-csv",
        "credit-mutuel-ofx",
        "boursorama-ofx",
        "bnp-ofx",
    ] {
        assert!(stdout.contains(nom), "profil {nom} absent de:\n{stdout}");
    }
}

/// Preuve minimale que la configuration livrée produit bien une contrepartie
/// de repli et une contrepartie de dictionnaire marchand, et que les deux sont
/// ouvertes dans le ledger d'exemple.
#[test]
fn extraction_repli_et_categorie_marchande_sont_ouvertes() {
    let dossier = dossier_scratch("extraction");
    let releve = dossier.join("releve.csv");
    std::fs::write(
        &releve,
        "Date,Description,Payee,Amount\n\
         2026-04-02,Boulangerie du coin,Boulangerie,-12.50\n\
         2026-04-03,NETFLIX,Netflix,-15.99\n",
    )
    .expect("relevé synthétique");

    let racine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = racine.join("examples/ledger/importers.toml");
    let main = racine.join("examples/ledger/main.beancount");

    let sortie = std::process::Command::new("rledger")
        .arg("extract")
        .arg("--config")
        .arg(&config)
        .arg("--importer")
        .arg("generic-euro-csv")
        .arg("--account")
        .arg("Assets:Banque:CompteCourant")
        .arg("--currency")
        .arg("EUR")
        .arg(&releve)
        .output();
    let Ok(sortie) = sortie else {
        eprintln!("rledger absent → test d'extraction ignoré");
        nettoyer(&dossier);
        return;
    };
    assert!(
        sortie.status.success(),
        "rledger refuse l'extraction : {}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let stdout = String::from_utf8_lossy(&sortie.stdout);
    for compte in ["Expenses:Divers", "Expenses:Subscriptions:Streaming"] {
        assert!(
            stdout.contains(compte),
            "contrepartie {compte} absente de l'extraction :\n{stdout}"
        );
    }

    let snapshot = Snapshot::load(&main).expect("ledger d'exemple chargeable");
    let ouverts: Vec<String> = snapshot
        .accounts()
        .into_iter()
        .map(|compte| compte.account)
        .collect();
    for compte in ["Expenses:Divers", "Expenses:Subscriptions:Streaming"] {
        assert!(
            ouverts.iter().any(|ouvert| ouvert == compte),
            "contrepartie {compte} absente du plan de comptes"
        );
    }

    // Le moteur OFX ignore `default_expense` du profil et poste un compte
    // fixe, qui doit lui aussi être ouvert.
    let releve_ofx = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../rpa-gui/tests/fixtures/import/bnp-2026-04.ofx");
    let sortie = std::process::Command::new("rledger")
        .arg("extract")
        .arg("--config")
        .arg(&config)
        .arg("--importer")
        .arg("bnp-ofx")
        .arg(&releve_ofx)
        .output()
        .expect("rledger disponible pour l'OFX");
    assert!(
        sortie.status.success(),
        "rledger refuse l'extraction OFX : {}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let stdout = String::from_utf8_lossy(&sortie.stdout);
    assert!(
        stdout.contains("Expenses:Unknown"),
        "le repli OFX doit être Expenses:Unknown :\n{stdout}"
    );
    assert!(
        ouverts.iter().any(|ouvert| ouvert == "Expenses:Unknown"),
        "Expenses:Unknown absent du plan de comptes"
    );

    nettoyer(&dossier);
}
