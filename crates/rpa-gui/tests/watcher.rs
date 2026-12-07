//! Test du watcher `notify` : toute écriture dans le dossier du ledger
//! déclenche une commande `Reload` (le débonçage est côté worker).

use std::sync::mpsc;
use std::time::Duration;

use rpa_gui::worker::{Command, demarrer, demarrer_watcher};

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

// spec: ouvrir-ledger/Worker unique et rechargement automatique/Modification externe du ledger
#[test]
fn rafale_de_rechargements_produit_un_seul_chargement() {
    let dir = std::env::temp_dir().join(format!(
        "rpa-debounce-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
    ));
    std::fs::create_dir_all(&dir).expect("scratch debounce");
    let main = dir.join("main.beancount");
    std::fs::write(&main, "option \"operating_currency\" \"EUR\"\n").expect("ledger scratch");

    let (tx, rx) = demarrer(main);
    let _initial = rx
        .recv_timeout(Duration::from_secs(30))
        .expect("chargement initial");

    // Deux rechargements rapprochés, comme en produit un éditeur qui écrit
    // deux fois : le debounce de 250 ms n'en laisse partir qu'un.
    tx.send(Command::Reload).expect("envoi du premier Reload");
    tx.send(Command::Reload).expect("envoi du second Reload");
    let _unique = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("un rechargement pour la rafale");
    assert!(
        rx.recv_timeout(Duration::from_millis(700)).is_err(),
        "une rafale ne doit produire qu'un seul rechargement"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// spec: ouvrir-ledger/Worker unique et rechargement automatique/Répertoire du ledger absent
#[test]
fn repertoire_absent_desactive_la_surveillance_sans_panique() {
    // Dossier jamais créé : la surveillance se désactive au lieu de paniquer,
    // et rien ne part (aucun Reload fantôme). Le démarrage de l'application
    // sur ce même cas, bannière comprise, est couvert par
    // `app::tests::demarrage_sur_un_repertoire_absent_affiche_la_banniere`.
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
