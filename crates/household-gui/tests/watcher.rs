//! Test du watcher `notify` : toute écriture dans le dossier du ledger
//! déclenche une commande `Reload` (le débonçage est côté worker).

use std::sync::mpsc;
use std::time::Duration;

use household_gui::worker::{Command, demarrer_watcher};

#[test]
fn ecriture_dans_le_ledger_declenche_un_reload() {
    let dir = std::env::temp_dir().join(format!(
        "household-watcher-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
    ));
    std::fs::create_dir_all(&dir).expect("scratch watcher");
    let main = dir.join("main.beancount");
    std::fs::write(&main, "option \"operating_currency\" \"EUR\"\n").expect("ledger scratch");

    let (tx, rx) = mpsc::channel();
    let _watcher = demarrer_watcher(&main, tx);
    // Laisse l'observation s'installer avant la modification.
    std::thread::sleep(Duration::from_millis(500));

    std::fs::write(
        &main,
        "option \"operating_currency\" \"EUR\"\noption \"title\" \"t\"\n",
    )
    .expect("modification du ledger");

    let recu = rx.recv_timeout(Duration::from_secs(10));
    let _ = std::fs::remove_dir_all(&dir);
    let recu = recu.expect("aucun Reload reçu après écriture");
    assert!(matches!(recu, Command::Reload), "commande inattendue");
}
