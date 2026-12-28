//! Point d'entrée de l'application « Comptabilité du foyer » (TUI ratatui).
//!
//! Usage : `rpa-tui [chemin/vers/main.beancount]` — sinon, chaîne de
//! résolution standard (variable `RPA_LEDGER`, puis champ `chemin_ledger` du
//! fichier de préférences `~/.config/RustPersonnalAccounting/config.toml`, puis le
//! ledger d'exemple du dépôt avec badge « données fictives »).
//! `rpa-tui --version` affiche `rpa-tui <version>` et sort en 0 sans initialiser
//! le terminal. Tout argument supplémentaire à `--version` est un usage invalide.
//! Pour du test : `COMPTA_ECRAN=journal|saisie|budget|rapports|graphiques|git|import|allocations`
//! (ou `epargne`) ouvre l'écran correspondant au démarrage (sans le tableau de bord),
//! `COMPTA_ECRAN=aucun` n'ouvre aucun écran — défaut : tableau de bord.
//! `COMPTA_FENETRE_LEDGER=1` ouvre le panneau « Ledger actif » au démarrage.

use std::error::Error;
use std::io;
use std::path::Path;

use crossterm::{
    ExecutableCommand,
    cursor::Show,
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use rpa_core::{VAR_ENV, resoudre_ledger};

use rpa_gui::app::{App, Onglet};
use rpa_gui::config::Config;

/// Restaure le terminal : chaque action est tentée indépendamment des
/// autres (un échec de `disable_raw_mode` ne saute pas l'écran principal).
fn restauration_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(
        io::stdout(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        Show
    );
}

/// Installe un hook de panic qui restaure le terminal puis délègue au hook
/// précédent (chaînage) : une panic échappe à la garde `Drop` du processus
/// appelant, pas à ce hook.
fn installer_hook_restauration<F>(restauration: F)
where
    F: Fn() + Send + Sync + 'static,
{
    let precedent = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restauration();
        precedent(info);
    }));
}

/// Garde `Drop` : la restauration s'exécute à la sortie normale, sur erreur
/// de démarrage et sur panic (le hook ci-dessus la déclenche aussi).
struct GardeTerminal<F: FnMut()> {
    restauration: F,
}

impl<F: FnMut()> Drop for GardeTerminal<F> {
    fn drop(&mut self) {
        (self.restauration)();
    }
}

/// Gère `--version` : écrit la version sur `out` et retourne `Some(0)` si c'est le
/// seul argument, écrit une erreur sur `err` et retourne `Some(2)` si des arguments
/// supplémentaires sont présents, retourne `None` si le premier argument n'est pas
/// `--version` (le suivant est alors un chemin de ledger).
fn gerer_version(args: &[String], out: &mut dyn io::Write, err: &mut dyn io::Write) -> Option<i32> {
    if args.first().map(String::as_str) != Some("--version") {
        return None;
    }
    if args.len() == 1 {
        let _ = writeln!(out, "rpa-tui {}", env!("CARGO_PKG_VERSION"));
        return Some(0);
    }
    let _ = writeln!(err, "✗ --version ne prend aucun argument");
    Some(2)
}

fn run() -> Result<(), Box<dyn Error>> {
    // `--version` répond avant toute initialisation : ni terminal, ni ledger.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = io::stdout();
    let mut err = io::stderr();
    if let Some(code) = gerer_version(&args, &mut out, &mut err) {
        std::process::exit(code);
    }

    // Chaîne de résolution partagée (rpa-core::resolution) : jamais de
    // chemin codé en dur dans la GUI.
    let config = Config::charger();
    let resolu = resoudre_ledger(
        args.first().map(Path::new),
        std::env::var(VAR_ENV).ok().as_deref(),
        config.chemin_ledger.as_deref(),
    );
    if let Some(avertissement) = &resolu.avertissement {
        eprintln!("⚠ {avertissement}");
    }

    // Écran alternatif + mode raw, avec restauration garantie : une panic
    // ou un `?` après activation ne doit pas laisser le terminal corrompu.
    installer_hook_restauration(restauration_terminal);
    enable_raw_mode()?;
    let _garde = GardeTerminal {
        restauration: restauration_terminal,
    };
    io::stdout().execute(EnterAlternateScreen)?;
    io::stdout().execute(EnableMouseCapture)?;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let ecran_env = std::env::var("COMPTA_ECRAN").ok();
    let ecran_demande = ecran_env.as_deref().map(str::trim);
    let onglet_initial = match ecran_demande {
        Some("aucun") => None,
        Some(v) => Onglet::depuis_env(Some(v)),
        None => Some(Onglet::TableauDeBord),
    };

    let params_au_demarrage =
        std::env::var("COMPTA_FENETRE_LEDGER").is_ok_and(|v| !v.is_empty() && v != "0");

    let mut app = App::new(resolu, onglet_initial, params_au_demarrage);

    let resultat = app.run(&mut terminal);

    Ok(resultat?)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Erreur fatale : {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garde_restaure_a_la_sortie() {
        let mut appels = 0;
        {
            let _garde = GardeTerminal {
                restauration: || appels += 1,
            };
        }
        assert_eq!(appels, 1, "la restauration s'exécute exactement une fois");
    }

    #[test]
    fn garde_restaure_apres_un_echec_de_demarrage() {
        // spec: naviguer-application/Restauration du terminal/Échec au démarrage
        fn demarrage(compteur: &std::cell::Cell<usize>) -> Result<(), &'static str> {
            let _garde = GardeTerminal {
                restauration: || compteur.set(compteur.get() + 1),
            };
            Err("terminal indisponible")
        }

        let compteur = std::cell::Cell::new(0);
        assert!(demarrage(&compteur).is_err());
        assert_eq!(
            compteur.get(),
            1,
            "la garde restaure avant de propager l'erreur"
        );
    }

    #[test]
    fn panique_restaure_le_terminal() {
        // spec: naviguer-application/Restauration du terminal/Panic en cours d'exécution
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };

        // Le hook est global : on restaure celui du processus après le test.
        let precedent = std::panic::take_hook();
        let appels = Arc::new(AtomicUsize::new(0));
        let compteur = Arc::clone(&appels);
        installer_hook_restauration(move || {
            compteur.fetch_add(1, Ordering::SeqCst);
        });

        let resultat = std::panic::catch_unwind(|| panic!("panique de test"));
        std::panic::set_hook(precedent);

        assert!(resultat.is_err(), "la panic est bien propagée");
        assert_eq!(
            appels.load(Ordering::SeqCst),
            1,
            "le hook restaure le terminal avant de propager la panic"
        );
    }

    #[test]
    fn version_rpa_tui_affichee() {
        // spec: valider-et-versionner/Version du binaire/Version de rpa-tui affichée
        let args = vec!["--version".to_string()];
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = gerer_version(&args, &mut out, &mut err);
        assert_eq!(code, Some(0));
        let sortie = String::from_utf8(out).unwrap();
        assert!(sortie.contains("rpa-tui"), "sortie: {sortie:?}");
        assert!(
            sortie.contains(env!("CARGO_PKG_VERSION")),
            "sortie: {sortie:?}"
        );
        assert!(err.is_empty(), "stderr ne doit pas être utilisé: {:?}", err);
    }

    #[test]
    fn version_rpa_tui_sans_terminal() {
        // spec: valider-et-versionner/Version du binaire/Aucun terminal requis
        // Prouve que gerer_version ne touche pas au terminal : elle n'utilise
        // que std::io::Write, aucune dépendance crossterm/ratatui.
        let args = vec!["--version".to_string()];
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = gerer_version(&args, &mut out, &mut err);
        assert_eq!(code, Some(0));
        assert!(!out.is_empty(), "la version doit être écrite");
    }

    #[test]
    fn version_rpa_tui_argument_en_trop() {
        // spec: valider-et-versionner/Version du binaire/Argument en trop pour rpa-tui
        let args = vec!["--version".to_string(), "foo".to_string()];
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = gerer_version(&args, &mut out, &mut err);
        assert_eq!(code, Some(2));
        assert!(out.is_empty(), "stdout ne doit pas être utilisé: {:?}", out);
        let erreur = String::from_utf8(err).unwrap();
        assert!(erreur.contains("--version"), "erreur: {erreur:?}");
    }
}
