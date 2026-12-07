//! Test du watcher `notify` : toute écriture dans le dossier du ledger
//! déclenche une commande `Reload` (le débonçage est côté worker).

use std::sync::mpsc;
use std::time::Duration;

use rpa_gui::worker::{Command, demarrer_watcher};

// spec: ouvrir-ledger/Worker unique et rechargement automatique/Modification externe du ledger
#[test]
fn ecriture_dans_le_ledger_declenche_un_reload() {
    let dir = std::env::temp_dir().join(format!(
        "rpa-watcher-{}-{}",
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

// spec: ouvrir-ledger/Worker unique et rechargement automatique/Répertoire du ledger absent
#[test]
fn repertoire_absent_desactive_la_surveillance_sans_panique() {
    // Dossier jamais créé : le watcher se tait au lieu de paniquer, et
    // l'application démarre avec sa bannière (pas de Reload fantôme).
    let main = std::env::temp_dir()
        .join(format!("rpa-watcher-absent-{}", std::process::id()))
        .join("main.beancount");
    let (tx, rx) = mpsc::channel();
    let watcher = demarrer_watcher(&main, tx);

    std::thread::sleep(Duration::from_millis(300));
    assert!(
        rx.try_recv().is_err(),
        "aucun rechargement ne doit être émis sans répertoire surveillé"
    );
    drop(watcher);
}
