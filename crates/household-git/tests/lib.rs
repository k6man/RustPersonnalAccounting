//! Tests d'intégration de `household-git` sur des **dépôts temporaires
//! réels** (libgit2, pas de simulation).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use household_git::{self, EtatFichier, FichierStatut};

fn scratch() -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let root = std::env::temp_dir().join(format!(
        "household-git-tests-{}-{nanos}-{seq}",
        std::process::id()
    ));
    // Dépôt = racine du scratch (ledger dans ledger/), initialisé via libgit2.
    let repo_dir = root.join("depot");
    fs::create_dir_all(repo_dir.join("ledger/transactions/2026")).expect("arborescence");
    git2::Repository::init(&repo_dir).expect("init du dépôt de test");
    repo_dir
}

/// Dépôt dont le ledger est **à la racine** (ADR-004 : dépôt séparé).
fn scratch_racine() -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let root = std::env::temp_dir().join(format!(
        "household-git-racine-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(root.join("transactions/2026")).expect("arborescence");
    git2::Repository::init(&root).expect("init du dépôt de test");
    root
}

fn ecrire(repo_dir: &Path, chemin: &str, contenu: &str) {
    let cible = repo_dir.join(chemin);
    if let Some(parent) = cible.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(cible, contenu).unwrap();
}

#[test]
fn cycle_complet_statut_index_commit_historique() {
    let repo_dir = scratch();
    ecrire(
        &repo_dir,
        "ledger/main.beancount",
        "option \"title\" \"Test\"\n",
    );
    let repo = household_git::decouvrir(&repo_dir.join("ledger")).expect("dépôt découvert");

    // Statut : tout nouveau (non suivi).
    let statuts = household_git::statut(&repo).expect("statut");
    assert!(statuts
        .iter()
        .any(|f| f.chemin == "ledger/main.beancount" && f.etats.contains(&EtatFichier::Nouveau)));

    // Indexation + commit initial.
    household_git::tout_indexer(&repo).expect("indexation");
    let oid = household_git::commit(&repo, "ledger: initial").expect("commit");
    assert_eq!(oid.len(), 7);

    // Plus rien à commiter.
    assert!(household_git::statut(&repo).expect("statut").is_empty());

    // Historique filtré sur le chemin du ledger.
    let historique = household_git::historique(&repo, &["ledger/main.beancount".to_string()], 10)
        .expect("historique");
    assert_eq!(historique.len(), 1);
    assert_eq!(historique[0].sujet, "ledger: initial");

    // Modification → statut modifié, diff non nul, message suggéré.
    ecrire(
        &repo_dir,
        "ledger/main.beancount",
        "option \"title\" \"Test v2\"\n",
    );
    ecrire(
        &repo_dir,
        "ledger/transactions/2026/04.beancount",
        "2026-04-10 * \"Test\"\n  Assets:Banque  -10.00 EUR\n  Expenses:Divers\n",
    );
    let statuts = household_git::statut(&repo).expect("statut");
    let main = statuts
        .iter()
        .find(|f| f.chemin == "ledger/main.beancount")
        .expect("main modifié");
    assert!(main.etats.contains(&EtatFichier::Modifie));

    let diff = household_git::resume_diff(&repo).expect("diff");
    assert_eq!(diff.fichiers, 2);
    assert!(diff.insertions > 0);

    assert_eq!(
        household_git::suggere_message(&statuts),
        "ledger: 2026-04 — saisie/édition (2 fichiers)"
    );

    // Commit des changements → l'historique filtré les contient.
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: 2026-04 — saisie/édition").expect("commit");
    let historique =
        household_git::historique(&repo, &["ledger".to_string()], 10).expect("historique");
    assert_eq!(historique.len(), 2);
    assert_eq!(
        historique[0].sujet, "ledger: 2026-04 — saisie/édition",
        "récent d'abord"
    );

    // Le diff est redevenu nul après commit.
    assert_eq!(
        household_git::resume_diff(&repo).expect("diff"),
        household_git::ResumeDiff::default()
    );

    let _ = fs::remove_dir_all(repo_dir.parent().unwrap());
}

#[test]
fn decouverte_echoue_hors_depot() {
    let racine = scratch();
    // Un sous-répertoire SANS dépôt parent : la scratch racine n'a pas de .git
    // (seul depot/ en aurait un).
    let erreur = household_git::decouvrir(racine.parent().unwrap());
    assert!(erreur.is_err(), "aucun .git au-dessus");
    let _ = fs::remove_dir_all(racine);
}

#[test]
fn historique_limite() {
    let repo_dir = scratch();
    let repo = household_git::decouvrir(&repo_dir).expect("dépôt");
    for i in 0..3 {
        ecrire(&repo_dir, "ledger/notes.txt", &format!("version {i}\n"));
        household_git::tout_indexer(&repo).expect("indexation");
        household_git::commit(&repo, &format!("ledger: étape {i}")).expect("commit");
    }
    let historique = household_git::historique(&repo, &[], 2).expect("historique");
    assert_eq!(historique.len(), 2, "limite appliquée");
    assert_eq!(historique[0].sujet, "ledger: étape 2", "du plus récent");

    // Filtrage par chemin : les commits touchant ledger/notes.txt.
    let notes = household_git::historique(&repo, &["ledger/notes.txt".to_string()], 10)
        .expect("historique filtré");
    assert_eq!(notes.len(), 3);
    let _ = fs::remove_dir_all(repo_dir.parent().unwrap());
}

// spec: valider-et-versionner/Historique et résumé de diff/Ledger à la racine du dépôt
#[test]
fn historique_filtre_sur_les_chemins_du_ledger() {
    let repo_dir = scratch_racine();
    let repo = household_git::decouvrir(&repo_dir).expect("dépôt");
    ecrire(&repo_dir, "main.beancount", "option \"title\" \"Test\"\n");
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: initial").expect("commit initial");

    ecrire(
        &repo_dir,
        "transactions/2026/04.beancount",
        "2026-04-10 * \"Test\"\n  Assets:Banque  -10.00 EUR\n  Expenses:Divers\n",
    );
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: 2026-04").expect("commit transactions");

    ecrire(&repo_dir, "notes.txt", "hors ledger\n");
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "notes").expect("commit hors ledger");

    let chemins = household_git::chemins_ledger(&repo, &repo_dir.join("main.beancount"));
    assert_eq!(
        chemins,
        vec![
            "main.beancount".to_string(),
            "transactions".to_string(),
            "budgets".to_string()
        ]
    );
    let historique = household_git::historique(&repo, &chemins, 10).expect("historique");
    let mut sujets: Vec<&str> = historique.iter().map(|c| c.sujet.as_str()).collect();
    sujets.sort_unstable();
    assert_eq!(
        sujets,
        vec!["ledger: 2026-04", "ledger: initial"],
        "le commit hors ledger est exclu"
    );

    // Un seul préfixe suffit : seuls les commits touchant `transactions/`.
    let transactions =
        household_git::historique(&repo, &["transactions".to_string()], 10).expect("historique");
    assert_eq!(transactions.len(), 1);

    // Les chemins sont relatifs au dépôt même si le ledger est dans un sous-dossier.
    let imbrique = scratch();
    let repo_imbrique = household_git::decouvrir(&imbrique).expect("dépôt");
    assert_eq!(
        household_git::chemins_ledger(&repo_imbrique, &imbrique.join("ledger/main.beancount")),
        vec![
            "ledger/main.beancount".to_string(),
            "ledger/transactions".to_string(),
            "ledger/budgets".to_string()
        ]
    );
    let _ = fs::remove_dir_all(&repo_dir);
    let _ = fs::remove_dir_all(imbrique.parent().unwrap());
}

// spec: valider-et-versionner/Historique et résumé de diff/Dépôt sans commit
#[test]
fn historique_vide_sans_commit() {
    let repo_dir = scratch_racine();
    let repo = household_git::decouvrir(&repo_dir).expect("dépôt");
    let historique =
        household_git::historique(&repo, &[], 10).expect("historique vide, pas une erreur");
    assert!(historique.is_empty());
    let _ = fs::remove_dir_all(&repo_dir);
}

// spec: valider-et-versionner/Historique et résumé de diff/Nouveau fichier mensuel non suivi
#[test]
fn resume_diff_compte_le_contenu_non_suivi() {
    let repo_dir = scratch_racine();
    let repo = household_git::decouvrir(&repo_dir).expect("dépôt");
    ecrire(&repo_dir, "main.beancount", "option \"title\" \"Test\"\n");
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: initial").expect("commit");

    ecrire(
        &repo_dir,
        "transactions/2026/06.beancount",
        "2026-06-01 * \"Test\"\n  Assets:Banque  -12.00 EUR\n  Expenses:Divers\n",
    );
    let diff = household_git::resume_diff(&repo).expect("diff");
    assert_eq!(diff.fichiers, 1);
    assert!(diff.insertions >= 3, "insertions = {}", diff.insertions);

    // Non-régression : un fichier suivi modifié garde ses statistiques.
    ecrire(
        &repo_dir,
        "main.beancount",
        "option \"title\" \"Test v2\"\n",
    );
    let diff = household_git::resume_diff(&repo).expect("diff");
    assert_eq!(diff.fichiers, 2);
    assert!(diff.insertions >= 4, "insertions = {}", diff.insertions);
    assert!(diff.suppressions >= 1);
    let _ = fs::remove_dir_all(&repo_dir);
}

// spec: valider-et-versionner/Statut par fichier/Fichier en conflit
#[test]
fn conflit_de_fusion_visible_et_commit_refuse() {
    let repo_dir = scratch_racine();
    let repo = household_git::decouvrir(&repo_dir).expect("dépôt");
    ecrire(&repo_dir, "main.beancount", "base\n");
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: base").expect("commit base");

    let base = repo.head().expect("HEAD").peel_to_commit().expect("commit");
    let branche = String::from_utf8_lossy(repo.head().expect("HEAD").name_bytes()).to_string();
    repo.branch("autre", &base, false).expect("branche");

    // Branche « autre » : même ligne modifiée.
    let autre = repo.revparse_single("refs/heads/autre").expect("référence");
    repo.checkout_tree(&autre, None).expect("checkout");
    repo.set_head("refs/heads/autre").expect("HEAD");
    ecrire(&repo_dir, "main.beancount", "autre\n");
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: autre").expect("commit");

    // Retour sur la branche d'origine, modification divergente.
    let base_objet = repo.find_object(base.id(), None).expect("objet");
    repo.checkout_tree(&base_objet, None).expect("checkout");
    repo.set_head(&branche).expect("HEAD");
    ecrire(&repo_dir, "main.beancount", "origine\n");
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: origine").expect("commit");

    let autre = repo
        .find_reference("refs/heads/autre")
        .expect("référence")
        .peel_to_commit()
        .expect("commit");
    let annotee = repo.find_annotated_commit(autre.id()).expect("annotée");
    repo.merge(&[&annotee], None, None)
        .expect("fusion conflictuelle");

    let statuts = household_git::statut(&repo).expect("statut");
    let entree = statuts
        .iter()
        .find(|f| f.chemin == "main.beancount")
        .expect("fichier en conflit visible");
    assert!(
        entree.etats.contains(&EtatFichier::Conflit),
        "états = {:?}",
        entree.etats
    );

    let erreur = household_git::commit(&repo, "ledger: fusion").expect_err("commit refusé");
    assert!(
        matches!(erreur, household_git::GitErreur::Conflit(_)),
        "erreur = {erreur}"
    );
    assert!(erreur.to_string().contains("main.beancount"));
    let _ = fs::remove_dir_all(&repo_dir);
}

// spec: valider-et-versionner/Statut par fichier/Changement de type
#[cfg(unix)]
#[test]
fn changement_de_type_signale_comme_modifie() {
    let repo_dir = scratch_racine();
    let repo = household_git::decouvrir(&repo_dir).expect("dépôt");
    ecrire(
        &repo_dir,
        "transactions/2026/04.beancount",
        "2026-04-01 * \"Test\"\n",
    );
    household_git::tout_indexer(&repo).expect("indexation");
    household_git::commit(&repo, "ledger: 2026-04").expect("commit");

    let cible = repo_dir.join("transactions/2026/04.beancount");
    fs::remove_file(&cible).expect("retrait du fichier");
    std::os::unix::fs::symlink("main.beancount", &cible).expect("lien symbolique");

    let statuts = household_git::statut(&repo).expect("statut");
    let entree = statuts
        .iter()
        .find(|f| f.chemin == "transactions/2026/04.beancount")
        .expect("changement de type visible");
    assert!(
        entree.etats.contains(&EtatFichier::Modifie),
        "états = {:?}",
        entree.etats
    );
    let _ = fs::remove_dir_all(&repo_dir);
}

fn etat(chemin: &str) -> FichierStatut {
    FichierStatut {
        chemin: chemin.to_string(),
        etats: vec![EtatFichier::Modifie],
    }
}

// spec: valider-et-versionner/Message suggéré/Nom de fichier non ASCII
#[test]
fn message_suggere_robuste_a_un_nom_non_ascii() {
    let message = household_git::suggere_message(&[etat("transactions/2026/€.beancount")]);
    assert_eq!(message, "ledger: mise à jour (1 fichier)");
}

// spec: valider-et-versionner/Message suggéré/Un seul fichier hors transactions
#[test]
fn message_suggere_pluriel_un_seul_fichier_budget() {
    assert_eq!(
        household_git::suggere_message(&[etat("budgets/2026.beancount")]),
        "ledger: budgets — édition (1 fichier)"
    );
    assert_eq!(
        household_git::suggere_message(&[
            etat("budgets/2026.beancount"),
            etat("budgets/2027.beancount")
        ]),
        "ledger: budgets — édition (2 fichiers)"
    );
}

// spec: valider-et-versionner/Message suggéré/Un seul mois
#[test]
fn message_suggere_un_mois() {
    assert_eq!(
        household_git::suggere_message(&[etat("transactions/2026/04.beancount")]),
        "ledger: 2026-04 — saisie/édition (1 fichier)"
    );
}
