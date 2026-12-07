//! Validation avant commit et écran Git, pilotés par le **worker réel** sur
//! des dépôts scratch : c'est le worker qui porte la règle « jamais de commit
//! d'un ledger invalide » côté application (ADR-002).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Receiver;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rpa_gui::worker::{Command, LoadOutcome, demarrer};

fn scratch(nom: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let dir = std::env::temp_dir().join(format!(
        "rpa-versionnement-{nom}-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("répertoire scratch");
    dir
}

/// Attend le prochain résultat du worker (le chargement initial, puis un par
/// commande).
fn attendre(rx: &Receiver<LoadOutcome>) -> LoadOutcome {
    rx.recv_timeout(Duration::from_secs(60))
        .expect("le worker doit répondre")
}

fn ecrire(dir: &Path, chemin: &str, contenu: &str) {
    let cible = dir.join(chemin);
    if let Some(parent) = cible.parent() {
        fs::create_dir_all(parent).expect("arborescence");
    }
    fs::write(cible, contenu).expect("écriture");
}

const AVERTISSEMENT: &str = "\
2026-01-01 open Assets:Cash EUR
2026-01-01 open Income:Salary EUR
2026-01-02 * \"Salaire\"
  Assets:Cash      10.00 EUR
  Income:Salary   -10.00 EUR
2026-02-01 close Assets:Cash
";

// spec: valider-et-versionner/Commit validé/Ledger invalide
#[test]
fn commit_refuse_quand_le_ledger_ne_se_charge_pas() {
    let dir = scratch("ledger-invalide");
    // Chaîne non refermée : erreur de chargement, pas seulement de validation.
    ecrire(&dir, "main.beancount", "option \"title\" \"x\n");
    git2::Repository::init(&dir).expect("dépôt");
    // Un fichier à commiter : le refus doit venir de la validation, pas du
    // statut vide.
    ecrire(&dir, "notes.txt", "à propos du ledger\n");

    let (tx, rx) = demarrer(dir.join("main.beancount"));
    let _ = attendre(&rx);

    tx.send(Command::GitCommit {
        message: "ledger: essai".to_string(),
    })
    .expect("commande envoyée");
    match attendre(&rx) {
        LoadOutcome::Refuse(motif) => {
            assert!(motif.contains("commit refusé"), "motif : {motif}");
            assert!(
                motif.contains("ledger invalide"),
                "le motif dit pourquoi : {motif}"
            );
        }
        autre => panic!("commit d'un ledger illisible refusé : {autre:?}"),
    }

    let repo = git2::Repository::open(&dir).expect("dépôt");
    assert!(repo.head().is_err(), "aucun commit créé");
    let _ = fs::remove_dir_all(&dir);
}

// spec: valider-et-versionner/Commit validé/Avertissements seuls
#[test]
fn commit_accepte_un_ledger_avec_avertissements_seuls() {
    let dir = scratch("avertissements");
    ecrire(&dir, "main.beancount", AVERTISSEMENT);
    let repo = git2::Repository::init(&dir).expect("dépôt");
    // Un premier commit pour que le statut suivant soit non vide.
    ecrire(&dir, "transactions/2026/01.beancount", "; mois\n");
    rpa_git::tout_indexer(&repo).expect("indexation");
    rpa_git::commit(&repo, "ledger: initial").expect("commit initial");
    ecrire(&dir, "transactions/2026/02.beancount", "; février\n");

    let (tx, rx) = demarrer(dir.join("main.beancount"));
    let _ = attendre(&rx);

    tx.send(Command::GitCommit {
        message: "ledger: 2026-02 — saisie/édition".to_string(),
    })
    .expect("commande envoyée");
    match attendre(&rx) {
        LoadOutcome::Git { donnees, message } => {
            assert!(donnees.disponible, "l'écran Git est chargé");
            let (texte, erreur) = message.expect("flash de commit");
            assert!(!erreur, "le commit doit réussir : {texte}");
            assert!(texte.contains("commité"), "flash : {texte}");
        }
        autre => panic!("commit d'un ledger valide accepté : {autre:?}"),
    }

    let comptes = rpa_git::historique(&repo, &[], 10).expect("historique");
    assert_eq!(comptes.len(), 2, "le commit a bien été créé : {comptes:?}");
    let _ = fs::remove_dir_all(&dir);
}

// spec: valider-et-versionner/Historique et résumé de diff/Dépôt introuvable
#[test]
fn ecran_git_informatif_sans_depot() {
    let dir = scratch("sans-depot");
    ecrire(&dir, "main.beancount", AVERTISSEMENT);

    let (tx, rx) = demarrer(dir.join("main.beancount"));
    let _ = attendre(&rx);

    tx.send(Command::GitStatut).expect("commande envoyée");
    match attendre(&rx) {
        LoadOutcome::Git { donnees, message } => {
            assert!(
                !donnees.disponible,
                "écran informatif sans dépôt, pas de données"
            );
            assert!(donnees.fichiers.is_empty() && donnees.historique.is_empty());
            let (_, erreur) = message.expect("motif affiché");
            assert!(erreur, "l'absence de dépôt est signalée, pas fatale");
        }
        autre => panic!("pas d'erreur fatale sans dépôt : {autre:?}"),
    }
    let _ = fs::remove_dir_all(&dir);
}

// spec: valider-et-versionner/Séparation des dépôts/Écran Git
#[test]
fn ecran_git_operere_sur_le_depot_du_ledger_resolu() {
    let dir = scratch("depot-ledger");
    ecrire(&dir, "main.beancount", AVERTISSEMENT);
    ecrire(&dir, "transactions/2026/01.beancount", "; mois\n");
    let repo = git2::Repository::init(&dir).expect("dépôt du ledger");
    rpa_git::tout_indexer(&repo).expect("indexation");
    rpa_git::commit(&repo, "ledger: initial").expect("commit initial");

    // Le dépôt découvert est celui du ledger résolu, pas celui du logiciel.
    let decouvert = rpa_git::decouvrir(&dir.join("main.beancount")).expect("dépôt");
    assert_eq!(
        decouvert
            .workdir()
            .expect("arbre de travail")
            .canonicalize()
            .expect("racine"),
        dir.canonicalize().expect("scratch"),
        "le dépôt opéré est celui du ledger"
    );

    let (tx, rx) = demarrer(dir.join("main.beancount"));
    let _ = attendre(&rx);
    tx.send(Command::GitStatut).expect("commande envoyée");
    match attendre(&rx) {
        LoadOutcome::Git { donnees, .. } => {
            assert!(donnees.disponible);
            let sujets: Vec<&str> = donnees
                .historique
                .iter()
                .map(|c| c.sujet.as_str())
                .collect();
            assert_eq!(
                sujets,
                vec!["ledger: initial"],
                "l'historique vient du dépôt du ledger"
            );
        }
        autre => panic!("statut git attendu : {autre:?}"),
    }
    let _ = fs::remove_dir_all(&dir);
}
