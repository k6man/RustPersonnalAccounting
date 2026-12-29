//! Point d'entrée de l'application « Comptabilité du foyer ».
//!
//! Usage : `rpa-gui [chemin/vers/main.beancount]` — lance l'interface GPUI par défaut.
//!        `rpa-gui --tui [chemin/vers/main.beancount]` — lance l'interface TUI ratatui.
//! Sinon, chaîne de résolution standard (variable `RPA_LEDGER`, puis champ `chemin_ledger`
//! du fichier de préférences `~/.config/RustPersonnalAccounting/config.toml`, puis le
//! ledger d'exemple du dépôt avec badge « données fictives »).
//! `rpa-gui --version` affiche `rpa-gui <version>` et sort en 0 sans initialiser
//! le terminal ou la GUI. Tout argument supplémentaire à `--version` est un usage invalide.
//! Pour du test TUI : `COMPTA_ECRAN=journal|saisie|budget|rapports|graphiques|git|import|allocations`
//! (ou `epargne`) ouvre l'écran correspondant au démarrage (sans le tableau de bord),
//! `COMPTA_ECRAN=aucun` n'ouvre aucun écran — défaut : tableau de bord.
//! `COMPTA_FENETRE_LEDGER=1` ouvre le panneau « Ledger actif » au démarrage (TUI uniquement).

use std::error::Error;
use std::io;
use std::path::Path;

use rpa_core::{VAR_ENV, resoudre_ledger};

use rpa_gui::config::Config;

/// Détecte si l'utilisateur a passé le flag `--tui`.
fn detecte_mode_tui(args: &[String]) -> bool {
    args.iter().any(|a| a == "--tui")
}

/// Filtre les arguments en retirant `--tui`.
fn filtrer_args_tui(args: &[String]) -> Vec<String> {
    args.iter().filter(|a| *a != "--tui").cloned().collect()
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
        let _ = writeln!(out, "rpa-gui {}", env!("CARGO_PKG_VERSION"));
        return Some(0);
    }
    let _ = writeln!(err, "✗ --version ne prend aucun argument");
    Some(2)
}

/// Lance l'interface TUI ratatui (code existant).
fn run_tui(args: &[String]) -> Result<(), Box<dyn Error>> {
    use crossterm::{
        ExecutableCommand,
        cursor::Show,
        event::{DisableMouseCapture, EnableMouseCapture},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    };
    use ratatui::{Terminal, backend::CrosstermBackend};
    use rpa_gui::ui::tui::app::{App, Onglet};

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

    // Restaure le terminal : chaque action est tentée indépendamment des
    // autres (un échec de `disable_raw_mode` ne saute pas l'écran principal).
    fn restauration_terminal() {
        let _ = disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            Show
        );
    }

    // Installe un hook de panic qui restaure le terminal puis délègue au hook
    // précédent (chaînage).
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

    // Garde `Drop` : la restauration s'exécute à la sortie normale, sur erreur
    // de démarrage et sur panic.
    struct GardeTerminal<F: FnMut()> {
        restauration: F,
    }

    impl<F: FnMut()> Drop for GardeTerminal<F> {
        fn drop(&mut self) {
            (self.restauration)();
        }
    }

    // Écran alternatif + mode raw, avec restauration garantie.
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

/// Lance l'interface GPUI.
fn run_gpui(_args: &[String]) -> Result<(), Box<dyn Error>> {
    use gpui::{
        App, Bounds, KeyBinding, WindowBounds, WindowOptions, actions, prelude::*, px, size,
    };
    use gpui_platform::application;
    use rpa_gui::ui::gpui::views::main::MainView;
    use rpa_gui::worker::donnees_fraiches;
    use rpa_core::Snapshot;

    actions!(rpa, [Quit]);

    // Charge le ledger d'exemple et construit les données
    let ledger_path = std::path::Path::new("examples/ledger/main.beancount");
    let snapshot = Snapshot::load(ledger_path)?;
    let ui_data = donnees_fraiches(&snapshot)
        .map_err(|e| format!("Erreur de chargement des données : {}", e))?;
    let dashboard_data = (*ui_data).tableau_de_bord.clone();
    let journal_data = (*ui_data).journal.clone();

    application().run(move |cx: &mut App| {
        // Initialise le thème gpui-component
        gpui_component::theme::init(cx);
        
        let bounds = Bounds::centered(None, size(px(1000.0), px(800.0)), cx);
        let dash_data = dashboard_data.clone();
        let jour_data = journal_data.clone();
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| MainView::new(dash_data.clone(), jour_data.clone()))
            },
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _window_id| {
            cx.quit();
        })
        .detach();
        cx.activate(true);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    });

    Ok(())
}

fn run() -> Result<(), Box<dyn Error>> {
    // `--version` répond avant toute initialisation.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = io::stdout();
    let mut err = io::stderr();
    if let Some(code) = gerer_version(&args, &mut out, &mut err) {
        std::process::exit(code);
    }

    // Détecte le mode TUI et filtre les arguments.
    let use_tui = detecte_mode_tui(&args);
    let filtered_args = filtrer_args_tui(&args);

    if use_tui {
        run_tui(&filtered_args)
    } else {
        run_gpui(&filtered_args)
    }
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
    fn detecte_mode_tui_avec_flag() {
        let args = vec!["--tui".to_string()];
        assert!(detecte_mode_tui(&args));
    }

    #[test]
    fn detecte_mode_tui_sans_flag() {
        let args = vec!["chemin/vers/ledger.beancount".to_string()];
        assert!(!detecte_mode_tui(&args));
    }

    #[test]
    fn filtrer_args_tui_retire_flag() {
        let args = vec!["--tui".to_string(), "ledger.beancount".to_string()];
        let filtered = filtrer_args_tui(&args);
        assert_eq!(filtered, vec!["ledger.beancount"]);
    }

    #[test]
    fn version_rpa_gui_affichee() {
        let args = vec!["--version".to_string()];
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = gerer_version(&args, &mut out, &mut err);
        assert_eq!(code, Some(0));
        let sortie = String::from_utf8(out).unwrap();
        assert!(sortie.contains("rpa-gui"), "sortie: {sortie:?}");
        assert!(
            sortie.contains(env!("CARGO_PKG_VERSION")),
            "sortie: {sortie:?}"
        );
        assert!(err.is_empty(), "stderr ne doit pas être utilisé: {:?}", err);
    }

    #[test]
    fn version_rpa_gui_argument_en_trop() {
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
