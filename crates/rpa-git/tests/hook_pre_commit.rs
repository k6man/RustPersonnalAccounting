//! Tests du hook `githooks/pre-commit` sur des **dépôts scratch réels** :
//! le hook est le garde-fou du dépôt du vrai ledger (ADR-004), il doit
//! refuser un ledger invalide, laisser passer les avertissements seuls, et
//! être attaché par `just setup-ledger` avec un chemin absolu.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Racine du dépôt logiciel (où vivent `githooks/` et le `justfile`).
fn racine_depot_logiciel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("racine du dépôt")
        .to_path_buf()
}

fn scratch(nom: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let dir = std::env::temp_dir().join(format!(
        "rpa-hook-{nom}-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("répertoire scratch");
    dir
}

/// Dépôt git scratch avec `main.beancount` déjà indexé.
fn depot_avec_ledger(nom: &str, ledger: &str) -> PathBuf {
    let dir = scratch(nom);
    fs::write(dir.join("main.beancount"), ledger).expect("ledger");
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "-A"]);
    dir
}

fn git(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("git doit être disponible")
}

/// Exécute le hook du dépôt logiciel depuis `dir` (comme le ferait git).
fn hook(dir: &Path) -> Output {
    Command::new("bash")
        .arg(racine_depot_logiciel().join("githooks/pre-commit"))
        .current_dir(dir)
        .output()
        .expect("bash doit être disponible")
}

/// Compte fermé avec un solde résiduel : `E1004`, avertissement seul.
const AVERTISSEMENT: &str = "\
2026-01-01 open Assets:Cash EUR
2026-01-01 open Income:Salary EUR
2026-01-02 * \"Salaire\"
  Assets:Cash      10.00 EUR
  Income:Salary   -10.00 EUR
2026-02-01 close Assets:Cash
";

/// Assertion de solde fausse : erreur fatale (`E2001`).
const ERREUR: &str = "\
2026-01-01 open Assets:Cash EUR
2026-01-01 open Income:Salary EUR
2026-01-02 * \"Salaire\"
  Assets:Cash      10.00 EUR
  Income:Salary   -10.00 EUR
2026-02-01 balance Assets:Cash 42.00 EUR
";

// spec: valider-et-versionner/Hook pre-commit/Commit invalide
#[test]
fn hook_refuse_un_ledger_invalide_indexe() {
    let dir = depot_avec_ledger("invalide", ERREUR);
    let sortie = hook(&dir);
    // `rledger check` écrit ses diagnostics sur la sortie standard ; le repli
    // `rpa` sur la sortie d'erreur — les deux sont acceptés ici.
    let affiche = format!(
        "{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    assert!(
        !sortie.status.success(),
        "le hook doit refuser le commit : {affiche}"
    );
    assert!(
        affiche.contains("E2001"),
        "le diagnostic est affiché : {affiche}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// spec: valider-et-versionner/Hook pre-commit/Avertissements seuls
#[test]
fn hook_accepte_un_ledger_avec_avertissements_seuls() {
    let dir = depot_avec_ledger("avertissement", AVERTISSEMENT);
    let sortie = hook(&dir);
    assert!(
        sortie.status.success(),
        "les avertissements ne bloquent pas le commit : stdout={} stderr={}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}

// spec: valider-et-versionner/Hook pre-commit/Hook partagé avec le dépôt du vrai ledger
#[test]
fn setup_ledger_attache_le_hook_avec_un_chemin_absolu() {
    let dir = scratch("partage");
    fs::write(dir.join("main.beancount"), "option \"title\" \"Foyer\"\n").expect("ledger");
    git(&dir, &["init", "-q"]);

    let sortie = Command::new("just")
        .arg("setup-ledger")
        .arg(&dir)
        .current_dir(racine_depot_logiciel())
        .output()
        .expect("just doit être disponible (dépendance de développement du dépôt)");
    assert!(
        sortie.status.success(),
        "just setup-ledger a échoué : {}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );

    let valeur = git(&dir, &["config", "core.hooksPath"]);
    assert!(valeur.status.success(), "core.hooksPath configuré");
    let chemin = PathBuf::from(String::from_utf8_lossy(&valeur.stdout).trim());
    assert!(chemin.is_absolute(), "chemin absolu attendu : {chemin:?}");
    assert_eq!(
        chemin.canonicalize().expect("hooksPath résolu"),
        racine_depot_logiciel()
            .join("githooks")
            .canonicalize()
            .expect("githooks/ résolu"),
        "le hook partagé vient du dépôt logiciel"
    );
    assert!(
        chemin.join("pre-commit").is_file(),
        "le hook pre-commit est présent sous core.hooksPath"
    );
    let _ = fs::remove_dir_all(&dir);
}
