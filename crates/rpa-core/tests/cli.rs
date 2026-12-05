//! Tests d'intégration du binaire `rpa` (repli du hook
//! `pre-commit` et artefact CI) : codes de sortie de `check`, analyse des
//! arguments de `balances`. Ledgers construits dans un scratch, jamais dans
//! `examples/ledger/`.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rpa_core::VAR_ENV;

const BIN: &str = env!("CARGO_BIN_EXE_rpa");

const VALIDE: &str = "\
2026-01-01 open Assets:Cash EUR
2026-01-01 open Income:Salary EUR
2026-01-02 * \"Salaire\"
  Assets:Cash      10.00 EUR
  Income:Salary   -10.00 EUR
";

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

/// Un avertissement (`E1004`) et une erreur fatale (`E2001`) dans le même
/// ledger.
const MIXTE: &str = "\
2026-01-01 open Assets:Cash EUR
2026-01-01 open Assets:Banque EUR
2026-01-01 open Income:Salary EUR
2026-01-02 * \"Salaire\"
  Assets:Cash      10.00 EUR
  Income:Salary   -10.00 EUR
2026-02-01 close Assets:Cash
2026-02-01 balance Assets:Banque 5.00 EUR
";

const INCLUDE_MANQUANT: &str = "include \"absent.beancount\"\n";

/// Sortie d'une exécution du binaire.
#[derive(Debug)]
struct Sortie {
    code: i32,
    stdout: String,
    stderr: String,
}

fn cli(args: &[&str]) -> Sortie {
    let output = Command::new(BIN)
        .args(args)
        .env_remove(VAR_ENV)
        .output()
        .expect("exécution de rpa");
    Sortie {
        code: output.status.code().expect("code de sortie"),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Écrit `contenu` dans `<scratch>/<nom>.beancount` et retourne son chemin.
fn ledger(contenu: &str, nom: &str) -> (PathBuf, PathBuf) {
    let racine = common::scratch_vide();
    let chemin = racine.join(format!("{nom}.beancount"));
    std::fs::write(&chemin, contenu).expect("écriture du ledger scratch");
    (racine, chemin)
}

fn str_de(chemin: &Path) -> &str {
    chemin.to_str().expect("chemin UTF-8")
}

// spec: valider-et-versionner/Commande check/Ledger valide
#[test]
fn check_ledger_valide_sort_en_zero() {
    let (racine, main) = ledger(VALIDE, "valide");
    let sortie = cli(&["check", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 0, "stderr: {}", sortie.stderr);
    assert!(sortie.stdout.contains("ledger valide"), "{}", sortie.stdout);
}

// spec: valider-et-versionner/Commande check/Include manquant
#[test]
fn check_include_manquant_sort_en_un() {
    let (racine, main) = ledger(INCLUDE_MANQUANT, "include");
    let sortie = cli(&["check", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 1, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stderr.contains("absent.beancount"),
        "le motif doit citer l'include manquant : {}",
        sortie.stderr
    );
}

#[test]
fn check_erreur_fatale_seule_sort_en_un() {
    let (racine, main) = ledger(ERREUR, "erreur");
    let sortie = cli(&["check", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 1, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stderr.contains("E2001"),
        "le diagnostic doit être affiché : {}",
        sortie.stderr
    );
}

// spec: valider-et-versionner/Commande check/Avertissements seuls
#[test]
fn check_avertissement_seul_sort_en_zero_et_l_affiche() {
    let (racine, main) = ledger(AVERTISSEMENT, "avertissement");
    let sortie = cli(&["check", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 0, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stderr.contains("E1004") && sortie.stderr.contains("avertissement"),
        "l'avertissement doit être affiché : {}",
        sortie.stderr
    );
    assert!(
        sortie.stdout.contains("ledger valide"),
        "sans erreur fatale, le ledger reste valide : {}",
        sortie.stdout
    );
}

// spec: valider-et-versionner/Commande check/Erreur fatale accompagnée d'avertissements
#[test]
fn check_erreur_et_avertissement_sort_en_un_et_affiche_les_deux() {
    let (racine, main) = ledger(MIXTE, "mixte");
    let sortie = cli(&["check", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 1, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stderr.contains("E1004") && sortie.stderr.contains("E2001"),
        "les deux diagnostics doivent être affichés : {}",
        sortie.stderr
    );
}

#[test]
fn check_usage_invalide_sort_en_deux() {
    let sortie = cli(&["check", "--inconnu"]);
    assert_eq!(sortie.code, 2, "stderr: {}", sortie.stderr);
    assert!(sortie.stderr.contains("usage"), "{}", sortie.stderr);
    assert_eq!(cli(&[]).code, 2);
    assert_eq!(cli(&["inexistante"]).code, 2);
}

// spec: valider-et-versionner/Commande balances/Date invalide
#[test]
fn balances_date_invalide_sort_en_deux() {
    let (racine, main) = ledger(VALIDE, "valide");
    let sortie = cli(&["balances", "--date", "2026-13-01", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 2, "stderr: {}", sortie.stderr);
    assert!(sortie.stderr.contains("date invalide"), "{}", sortie.stderr);
}

// spec: valider-et-versionner/Commande balances/Date seule
#[test]
fn balances_date_seule_resout_le_ledger_et_filtre_a_la_date() {
    let (racine, main) = ledger(VALIDE, "valide");
    let output = Command::new(BIN)
        .args(["balances", "--date", "2026-01-15"])
        .env(VAR_ENV, &main)
        .output()
        .expect("exécution de rpa");
    common::cleanup(&racine);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Assets:Cash") && stdout.contains("10.00"),
        "soldes attendus à la date : {stdout}"
    );
}

// spec: valider-et-versionner/Commande balances/Chemin puis date
#[test]
fn balances_chemin_puis_date_comme_l_ordre_inverse() {
    let (racine, main) = ledger(VALIDE, "valide");
    let apres = cli(&["balances", str_de(&main), "--date", "2026-01-15"]);
    let avant = cli(&["balances", "--date", "2026-01-15", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(apres.code, 0, "stderr: {}", apres.stderr);
    assert_eq!(avant.code, 0, "stderr: {}", avant.stderr);
    assert_eq!(apres.stdout, avant.stdout);
    assert!(
        apres.stdout.contains("Assets:Cash") && apres.stdout.contains("10.00"),
        "soldes attendus à la date : {}",
        apres.stdout
    );
}

// spec: valider-et-versionner/Commande balances/Forme collée refusée
#[test]
fn balances_forme_collee_refusee() {
    let (racine, main) = ledger(VALIDE, "valide");
    let sortie = cli(&["balances", "--date=2026-01-15", str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 2, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stderr.contains("--date AAAA-MM-JJ"),
        "le message doit donner la forme attendue : {}",
        sortie.stderr
    );
}

// spec: valider-et-versionner/Commande balances/Valeur manquante
#[test]
fn balances_date_sans_valeur_sort_en_deux() {
    let (racine, main) = ledger(VALIDE, "valide");
    let sortie = cli(&["balances", str_de(&main), "--date"]);
    common::cleanup(&racine);
    assert_eq!(sortie.code, 2, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stderr.contains("--date attend une date"),
        "le message doit attendre une date : {}",
        sortie.stderr
    );
}

// spec: valider-et-versionner/Version du binaire/Version affichée
#[test]
fn version_affiche_la_version_du_workspace() {
    let sortie = cli(&["--version"]);
    let attendu = format!("rpa {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(sortie.code, 0, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stdout.contains(&attendu),
        "la version du workspace doit être affichée ({attendu}) : {}",
        sortie.stdout
    );
    assert!(
        sortie.stderr.is_empty(),
        "la version ne doit produire aucun diagnostic : {}",
        sortie.stderr
    );
}

// spec: valider-et-versionner/Version du binaire/Aucun ledger requis
#[test]
fn version_sans_ledger_resolu_sort_en_zero() {
    let output = Command::new(BIN)
        .arg("--version")
        .env(VAR_ENV, "/chemin/inexistant/main.beancount")
        .output()
        .expect("exécution de rpa");
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(env!("CARGO_PKG_VERSION")),
        "la version doit être affichée malgré le ledger introuvable : {stdout}"
    );
}

// spec: valider-et-versionner/Version du binaire/Argument en trop
#[test]
fn version_avec_argument_sort_en_deux() {
    let sortie = cli(&["--version", "check"]);
    assert_eq!(sortie.code, 2, "stderr: {}", sortie.stderr);
    assert!(
        sortie.stderr.contains("--version ne prend aucun argument"),
        "le motif doit être explicite : {}",
        sortie.stderr
    );
    assert!(sortie.stderr.contains("usage"), "{}", sortie.stderr);
}

#[test]
fn balances_option_inconnue_ou_argument_en_trop_sort_en_deux() {
    let (racine, main) = ledger(VALIDE, "valide");
    let inconnue = cli(&["balances", "--bogus", str_de(&main)]);
    let double = cli(&["balances", str_de(&main), str_de(&main)]);
    common::cleanup(&racine);
    assert_eq!(inconnue.code, 2, "stderr: {}", inconnue.stderr);
    assert_eq!(double.code, 2, "stderr: {}", double.stderr);
}
