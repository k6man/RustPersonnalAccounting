//! CLI `rpa` : validation et soldes du ledger.
//!
//! Rôle : repli canonique du hook `pre-commit` (quand `rledger` n'est pas
//! installé) et artefact CI. Usage :
//!
//! ```text
//! rpa check [<main.beancount>]    # exit 0 valide, 1 invalide, 2 usage
//! rpa balances [<main.beancount>] [--date AAAA-MM-JJ]
//! rpa --version                   # version du binaire, exit 0
//! ```
//!
//! `--version` répond sans toucher au disque : la version vient de
//! `Cargo.toml` à la compilation, aucune résolution de ledger n'est lancée.
//!
//! Les arguments de `balances` sont acceptés dans n'importe quel ordre ; la
//! valeur de `--date` est l'argument **suivant** (forme séparée uniquement,
//! `--date=…` est refusée). Sans chemin explicite, la chaîne de résolution
//! standard s'applique (variable
//! `RPA_LEDGER`, puis ledger d'exemple du dépôt avec avertissement) — cf.
//! `rpa_core::resolution`.

use std::path::{Path, PathBuf};

use rpa_core::{ModeLedger, Snapshot, Through, VAR_ENV, resoudre_ledger};
use rustledger_core::NaiveDate;
use rustledger_loader::ErrorSeverity;

const USAGE: &str = "usage: rpa check [<main.beancount>]\n       rpa balances [<main.beancount>] [--date AAAA-MM-JJ]\n       rpa --version\n\nbalances : arguments dans n'importe quel ordre, valeur de --date dans l'argument suivant";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(run(&args));
}

fn run(args: &[String]) -> i32 {
    // `--version` répond avant tout : ni sous-commande, ni résolution de
    // ledger. Comme les autres commandes, il n'admet aucun argument en trop.
    if args.first().map(String::as_str) == Some("--version") {
        if args.len() == 1 {
            println!("rpa {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        eprintln!("✗ --version ne prend aucun argument");
        eprintln!("{USAGE}");
        return 2;
    }
    let Some(command) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return 2;
    };
    match command {
        "check" => match parse_chemin(&args[1..]) {
            Ok(chemin) => check(&chemin_ledger(chemin)),
            Err(()) => {
                eprintln!("{USAGE}");
                2
            }
        },
        "balances" => match parse_balances(&args[1..]) {
            Ok((chemin, date)) => balances(&chemin_ledger(chemin), date),
            Err(()) => {
                eprintln!("{USAGE}");
                2
            }
        },
        _ => {
            eprintln!("{USAGE}");
            2
        }
    }
}

/// Chemin positionnel optionnel de `check` : zéro ou un argument, jamais une
/// option.
fn parse_chemin(args: &[String]) -> Result<Option<PathBuf>, ()> {
    match args {
        [] => Ok(None),
        [seul] if !seul.starts_with('-') => Ok(Some(PathBuf::from(seul))),
        _ => Err(()),
    }
}

/// Arguments de `balances` : chemin positionnel optionnel et `--date AAAA-MM-JJ`
/// (valeur dans l'argument **suivant**), dans n'importe quel ordre. Une forme
/// collée `--date=…`, une date illisible, une valeur manquante, une option
/// inconnue ou un argument en trop sont un usage invalide (code 2).
fn parse_balances(args: &[String]) -> Result<(Option<PathBuf>, Option<NaiveDate>), ()> {
    let mut chemin = None;
    let mut date = None;
    let mut restants = args.iter();
    while let Some(arg) = restants.next() {
        if arg == "--date" {
            // Forme séparée : le jeton suivant est toujours la valeur, même
            // s'il commence par `-` — une date invalide reste une erreur.
            let Some(brut) = restants.next() else {
                eprintln!("✗ --date attend une date : --date AAAA-MM-JJ");
                return Err(());
            };
            let Ok(jour) = brut.parse::<NaiveDate>() else {
                eprintln!("✗ date invalide : {brut} (attendu AAAA-MM-JJ)");
                return Err(());
            };
            if date.replace(jour).is_some() {
                eprintln!("✗ --date donnée plusieurs fois");
                return Err(());
            }
        } else if arg.starts_with("--date=") {
            // Forme collée : non acceptée, une seule syntaxe (change
            // `date-separee-pour-balances`). Le message dit la forme attendue.
            eprintln!("✗ --date prend sa valeur dans l'argument suivant : --date AAAA-MM-JJ");
            return Err(());
        } else if arg.starts_with('-') {
            eprintln!("✗ option inconnue : {arg}");
            return Err(());
        } else if chemin.replace(PathBuf::from(arg)).is_some() {
            eprintln!("✗ argument en trop : {arg}");
            return Err(());
        }
    }
    Ok((chemin, date))
}

/// Chemin explicite, sinon chaîne de résolution standard (jamais de panique).
fn chemin_ledger(explicite: Option<PathBuf>) -> PathBuf {
    if let Some(chemin) = explicite {
        return chemin;
    }
    let resolu = resoudre_ledger(None, std::env::var(VAR_ENV).ok().as_deref(), None);
    if let Some(avertissement) = &resolu.avertissement {
        eprintln!("⚠ avertissement de résolution : {avertissement}");
    }
    if resolu.mode == ModeLedger::Exemple {
        eprintln!(
            "⚠ ledger d'exemple (données fictives) : {}",
            resolu.chemin.display()
        );
    }
    resolu.chemin
}

/// Validation complète : exit 0 si aucune **erreur fatale**, 1 sinon (une
/// erreur de *chargement* — include manquant — compte comme invalide). Les
/// avertissements sont affichés sans changer le code, comme `rledger check`.
fn check(main: &Path) -> i32 {
    match Snapshot::load(main) {
        Ok(snapshot) => {
            let diagnostics = snapshot.errors();
            let mut erreurs = 0usize;
            let mut avertissements = 0usize;
            for diagnostic in diagnostics {
                let where_clause = diagnostic
                    .location
                    .as_ref()
                    .map(|l| format!(" ({}:{})", l.file.display(), l.line))
                    .unwrap_or_default();
                if diagnostic.severity == ErrorSeverity::Error {
                    erreurs += 1;
                    eprintln!(
                        "✗ [{} {}] {}{}",
                        diagnostic.code, diagnostic.phase, diagnostic.message, where_clause
                    );
                } else {
                    avertissements += 1;
                    eprintln!(
                        "⚠ [{} {}] {}{}",
                        diagnostic.code, diagnostic.phase, diagnostic.message, where_clause
                    );
                }
            }
            if avertissements > 0 {
                eprintln!("⚠ {avertissements} avertissement(s)");
            }
            if erreurs == 0 {
                println!("✓ ledger valide : {}", main.display());
                0
            } else {
                eprintln!("✗ {erreurs} erreur(s) de validation");
                1
            }
        }
        Err(load) => {
            eprintln!("✗ chargement impossible : {load}");
            1
        }
    }
}

/// Soldes finaux (par compte, par devise), au jour donné (compris) ou à
/// la toute fin du ledger. Format prêt pour la console et les scripts.
fn balances(main: &Path, day: Option<NaiveDate>) -> i32 {
    let Ok(snapshot) = Snapshot::load(main) else {
        eprintln!("✗ chargement impossible : {}", main.display());
        return 1;
    };
    let balances = match day {
        Some(day) => snapshot.balances_at(day, Through::EndOfDay),
        None => snapshot.balances_at_end(),
    };
    match balances {
        Ok(rows) => {
            for row in &rows {
                for (currency, amount) in &row.amounts {
                    println!("{account:44} {currency:5} {amount}", account = row.account);
                }
            }
            0
        }
        Err(balance_failure) => {
            eprintln!("✗ calcul des soldes impossible : {balance_failure}");
            1
        }
    }
}
