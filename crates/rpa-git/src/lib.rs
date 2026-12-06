//! Opérations git sur le dépôt du ledger, via **git2** (libgit2 en
//! processus — pas de binaire `git`, cf. ADR-002).
//!
//! ⚠ **Choix documenté (ADR-002)** : git2 n'exécute pas les hooks ; la
//! validation du ledger **avant** commit est faite côté application
//! (worker : `Snapshot::load` sans erreur), en complément du hook
//! pre-commit qui couvre les commits passant par la CLI.
//!
//! Tout est testé sur des dépôts temporaires réels — aucune simulation.

use std::path::Path;

pub use git2::Repository;
use git2::{Sort, Status};
use thiserror::Error;

/// Erreurs git (emballage lisible de `git2::Error`).
#[derive(Debug, Error)]
pub enum GitErreur {
    /// Dépôt introuvable au-dessus du chemin fourni.
    #[error("dépôt git introuvable au-dessus de {0}")]
    Introuvable(String),
    /// Erreur libgit2.
    #[error("git : {0}")]
    Git(#[from] git2::Error),
    /// Index non fusionné : le commit est refusé.
    #[error("conflit non résolu : {0}")]
    Conflit(String),
}

/// État d'un fichier par rapport à l'index et au dernier commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatFichier {
    /// Nouveau (non suivi / dans l'index).
    Nouveau,
    /// Modifié (index ou arborescence).
    Modifie,
    /// Supprimé.
    Supprime,
    /// Renommé.
    Renomme,
    /// En conflit de fusion (index non résolu).
    Conflit,
}

impl EtatFichier {
    /// Libellé français pour l'écran Git.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            Self::Nouveau => "nouveau",
            Self::Modifie => "modifié",
            Self::Supprime => "supprimé",
            Self::Renomme => "renommé",
            Self::Conflit => "conflit",
        }
    }
}

/// Un fichier modifié, avec ses états (index **et** arborescence peuvent
/// cumuler : « modifié, indexé »).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FichierStatut {
    pub chemin: String,
    /// Chemin d'origine quand l'entrée est un renommage.
    pub origine: Option<String>,
    pub etats: Vec<EtatFichier>,
}

/// Une entrée d'historique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitInfo {
    /// OID court (7 caractères).
    pub oid: String,
    /// Première ligne du message.
    pub sujet: String,
    /// Date au format ISO (`2026-10-29 14:32`).
    pub date: String,
    pub auteur: String,
}

/// OID court (7 caractères max, sans panique si plus court).
fn oid_court(oid: &git2::Oid) -> String {
    let s = oid.to_string();
    s[..s.len().min(7)].to_string()
}

/// Résumé du diff index+arborescence vs HEAD.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResumeDiff {
    pub fichiers: usize,
    pub insertions: usize,
    pub suppressions: usize,
}

/// Découvre le dépôt contenant `chemin` (remonte jusqu'au `.git`).
///
/// # Erreurs
/// [`GitErreur::Introuvable`] si aucun dépôt n'englobe le chemin.
pub fn decouvrir(chemin: &Path) -> Result<Repository, GitErreur> {
    Repository::discover(chemin).map_err(|_| GitErreur::Introuvable(chemin.display().to_string()))
}

/// Statut de tous les fichiers modifiés (index + arborescence).
///
/// # Erreurs
/// Propage les erreurs libgit2.
pub fn statut(repo: &Repository) -> Result<Vec<FichierStatut>, GitErreur> {
    let mut options = git2::StatusOptions::new();
    options
        .include_untracked(true)
        .recurse_untracked_dirs(true)
        // Sans ces deux options, libgit2 ne renseigne jamais WT_RENAMED /
        // INDEX_RENAMED : un renommage sort en « supprimé » + « nouveau ».
        .renames_head_to_index(true)
        .renames_index_to_workdir(true);
    let statuses = repo.statuses(Some(&mut options))?;
    let mut out = Vec::new();
    for entree in statuses.iter() {
        let Some(chemin) = entree.path().ok() else {
            continue;
        };
        let mut chemin = chemin.to_string();
        let s = entree.status();
        let mut etats = Vec::new();
        if s.intersects(Status::WT_NEW | Status::INDEX_NEW) {
            etats.push(EtatFichier::Nouveau);
        }
        if s.intersects(Status::WT_MODIFIED | Status::INDEX_MODIFIED) {
            etats.push(EtatFichier::Modifie);
        }
        if s.intersects(Status::WT_DELETED | Status::INDEX_DELETED) {
            etats.push(EtatFichier::Supprime);
        }
        if s.intersects(Status::WT_RENAMED | Status::INDEX_RENAMED) {
            etats.push(EtatFichier::Renomme);
        }
        // Un changement de type (fichier ↔ répertoire, lien ↔ fichier) est
        // signalé comme une modification : il disparaissait sinon du statut.
        if s.intersects(Status::WT_TYPECHANGE | Status::INDEX_TYPECHANGE)
            && !etats.contains(&EtatFichier::Modifie)
        {
            etats.push(EtatFichier::Modifie);
        }
        // Un conflit de fusion reste visible (et bloque le commit).
        if s.contains(Status::CONFLICTED) {
            etats.push(EtatFichier::Conflit);
        }
        if etats.is_empty() {
            continue;
        }
        // Pour un renommage, libgit2 expose l'ancien chemin dans l'entrée de
        // statut : le nouveau vient du delta, l'origine de son `old_file`.
        let mut origine = None;
        if etats.contains(&EtatFichier::Renomme)
            && let Some(delta) = entree.head_to_index().or_else(|| entree.index_to_workdir())
        {
            if let Some(nouveau) = delta.new_file().path() {
                chemin = nouveau.to_string_lossy().into_owned();
            }
            if let Some(ancien) = delta.old_file().path() {
                origine = Some(ancien.to_string_lossy().into_owned());
            }
        }
        out.push(FichierStatut {
            chemin,
            origine,
            etats,
        });
    }
    // Rendu déterministe (l'ordre de libgit2 dépend de l'index).
    out.sort_by(|a, b| a.chemin.cmp(&b.chemin));
    Ok(out)
}

/// Indexe tout (fichiers modifiés + nouveaux, pas les suppressions
/// manuelles d'arborescence) et écrit l'index.
///
/// # Erreurs
/// Propage les erreurs libgit2.
pub fn tout_indexer(repo: &Repository) -> Result<(), GitErreur> {
    let mut index = repo.index()?;
    index.add_all(["*"], git2::IndexAddOption::DEFAULT, None)?;
    // Les suppressions de l'arborescence doivent aussi passer dans l'index.
    index.update_all(["*"], None)?;
    index.write()?;
    Ok(())
}

/// Crée un commit de l'index courant sur la branche HEAD.
///
/// Refuse le commit tant que l'index contient un fichier en conflit de
/// fusion ([`GitErreur::Conflit`]).
///
/// # Erreurs
/// Propage les erreurs libgit2 (index vide compris) et refuse un index non
/// fusionné.
pub fn commit(repo: &Repository, message: &str) -> Result<String, GitErreur> {
    let mut index = repo.index()?;
    let conflits = chemins_en_conflit(&index)?;
    if !conflits.is_empty() {
        return Err(GitErreur::Conflit(conflits.join(", ")));
    }
    index.write()?;
    let tree_oid = index.write_tree()?;
    let arbre = repo.find_tree(tree_oid)?;

    let (nom, courriel) = identite(repo);
    let signature = git2::Signature::now(&nom, &courriel)?;

    // Parent = HEAD (peut ne pas exister : premier commit).
    let head_commit = repo
        .head()
        .ok()
        .and_then(|reference| reference.peel_to_commit().ok());
    let parents_refs: Vec<&git2::Commit> = head_commit.iter().collect();

    let oid = repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        message,
        &arbre,
        &parents_refs,
    )?;
    Ok(oid_court(&oid))
}

/// Chemins des entrées d'index en conflit (dédupliqués, triés).
fn chemins_en_conflit(index: &git2::Index) -> Result<Vec<String>, GitErreur> {
    if !index.has_conflicts() {
        return Ok(Vec::new());
    }
    let mut chemins = Vec::new();
    for conflit in index.conflicts()? {
        let conflit = conflit?;
        let entree = conflit
            .our
            .as_ref()
            .or(conflit.their.as_ref())
            .or(conflit.ancestor.as_ref());
        if let Some(entree) = entree {
            chemins.push(String::from_utf8_lossy(&entree.path).to_string());
        }
    }
    chemins.sort();
    chemins.dedup();
    Ok(chemins)
}

/// Chemins du ledger relatifs à la racine du dépôt, pour filtrer l'historique.
///
/// Le ledger peut être à la racine du dépôt (`main.beancount`,
/// `transactions/`, `budgets/`) ou dans un sous-répertoire.
#[must_use]
pub fn chemins_ledger(repo: &Repository, main: &Path) -> Vec<String> {
    let secours = || {
        vec![
            "main.beancount".to_string(),
            "transactions".to_string(),
            "budgets".to_string(),
        ]
    };
    let Some(workdir) = repo.workdir() else {
        return secours();
    };
    let racine = main.parent().unwrap_or(workdir);
    let (Ok(racine), Ok(workdir)) = (racine.canonicalize(), workdir.canonicalize()) else {
        return secours();
    };
    let Ok(prefixe) = racine.strip_prefix(&workdir) else {
        return secours();
    };
    let prefixe = prefixe.to_string_lossy().replace('\\', "/");
    let joindre = |nom: &str| {
        if prefixe.is_empty() {
            nom.to_string()
        } else {
            format!("{prefixe}/{nom}")
        }
    };
    vec![
        joindre("main.beancount"),
        joindre("transactions"),
        joindre("budgets"),
    ]
}

/// Identité du committer : config git du dépôt/global, repli local si absente.
fn identite(repo: &Repository) -> (String, String) {
    let config = repo.config().ok();
    let lire = |cle: &str| -> Option<String> {
        config
            .as_ref()
            .and_then(|c| c.get_string(cle).ok())
            .filter(|v| !v.trim().is_empty())
    };
    let nom = lire("user.name").unwrap_or_else(|| "Comptabilité du foyer".to_string());
    let courriel = lire("user.email").unwrap_or_else(|| "ledger@local".to_string());
    (nom, courriel)
}

/// Historique (du plus récent), éventuellement limité aux commits touchant
/// au moins un des `chemins` (préfixes relatifs à la racine du dépôt).
///
/// Un dépôt sans aucun commit rend un historique vide.
///
/// # Erreurs
/// Propage les erreurs libgit2.
pub fn historique(
    repo: &Repository,
    chemins: &[String],
    limite: usize,
) -> Result<Vec<CommitInfo>, GitErreur> {
    // HEAD non née (dépôt fraîchement initialisé) : aucun commit, et
    // `push_head` échouerait (« reference 'refs/heads/main' not found »).
    if repo.head().is_err() {
        return Ok(Vec::new());
    }
    let mut revwalk = repo.revwalk()?;
    revwalk.set_sorting(Sort::TIME)?;
    if let Err(e) = revwalk.push_head() {
        return match e.code() {
            git2::ErrorCode::UnbornBranch | git2::ErrorCode::NotFound => Ok(Vec::new()),
            _ => Err(e.into()),
        };
    }

    let mut out = Vec::new();
    for oid in revwalk {
        let oid = oid?;
        let commit = repo.find_commit(oid)?;
        if !chemins.is_empty() && !touche_chemins(&commit, chemins)? {
            continue;
        }
        let time = commit.time();
        // Horodatage UTC, format « 2026-10-29 14:32 ».
        let date = jiff::Timestamp::from_second(time.seconds())
            .map(|t| t.to_zoned_datetime(jiff::tz::TimeZone::UTC))
            .map(|z| z.strftime("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();
        out.push(CommitInfo {
            oid: oid_court(&oid),
            sujet: commit.summary().ok().flatten().unwrap_or("").to_string(),
            date,
            auteur: commit.author().name().unwrap_or("").to_string(),
        });
        if out.len() >= limite {
            break;
        }
    }
    Ok(out)
}

/// Le commit touche-t-il au moins un de ces chemins ?
fn touche_chemins(commit: &git2::Commit, chemins: &[String]) -> Result<bool, GitErreur> {
    for chemin in chemins {
        if touche_chemin(commit, chemin)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Le commit touche-t-il ce chemin ? Compare l'entrée d'arbre avec celle de
/// **tous** les parents (commits de fusion inclus) : le fichier est touche
/// si son OID differe du courant dans au moins un parent.
fn touche_chemin(commit: &git2::Commit, chemin: &str) -> Result<bool, GitErreur> {
    let oid_noeud = |arbre: &git2::Tree| -> Option<git2::Oid> {
        arbre
            .get_path(Path::new(chemin))
            .ok()
            .map(|entree| entree.id())
    };
    let courant = oid_noeud(&commit.tree()?);

    // Commit racine (sans parent) : tout fichier present est cree.
    if commit.parent_count() == 0 {
        return Ok(courant.is_some());
    }

    // Commits de fusion : plusieurs parents. Touche si le fichier differe
    // du courant dans au moins un parent.
    for parent in commit.parents() {
        let parent_oid = parent.tree().ok().and_then(|t| oid_noeud(&t));
        if courant != parent_oid {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Résumé du diff HEAD → index+arborescence (fichiers, insertions,
/// suppressions).
///
/// # Erreurs
/// Propage les erreurs libgit2.
pub fn resume_diff(repo: &Repository) -> Result<ResumeDiff, GitErreur> {
    let head_arbre = repo
        .head()
        .ok()
        .and_then(|reference| reference.peel_to_tree().ok());
    let mut options = git2::DiffOptions::new();
    // Les fichiers non suivis comptent aussi (nouvelles transactions),
    // contenu compris : sinon un fichier neuf affiche 0 insertion.
    options
        .include_untracked(true)
        .recurse_untracked_dirs(true)
        .show_untracked_content(true);
    let mut diff = repo.diff_tree_to_workdir_with_index(head_arbre.as_ref(), Some(&mut options))?;
    // Un renommage doit compter un fichier, pas une suppression + un ajout.
    diff.find_similar(None)?;
    let stats = diff.stats()?;
    Ok(ResumeDiff {
        fichiers: stats.files_changed(),
        insertions: stats.insertions(),
        suppressions: stats.deletions(),
    })
}

/// Suggère un message de commit d'après les fichiers modifiés :
/// mois des transactions (`…/transactions/AAAA/MM.beancount`, quel que soit
/// le préfixe — `ledger/transactions/…` dans le dépôt réel), budgets, etc.
/// Format : `ledger: AAAA-MM — saisie/édition (N fichier(s))`.
#[must_use]
pub fn suggere_message(fichiers: &[FichierStatut]) -> String {
    let mois_fichier = |chemin: &str| -> Option<String> {
        // …/transactions/2026/04.beancount → 2026-04
        let morceaux: Vec<&str> = chemin.split('/').collect();
        let position = morceaux.iter().position(|m| *m == "transactions")?;
        let annee = morceaux.get(position + 1)?;
        let fichier = morceaux.get(position + 2)?;
        let mois = fichier.strip_suffix(".beancount")?;
        // Deux chiffres ASCII exactement : un nom non ASCII (ex. « € ») ne
        // doit pas être découpé en octets (panic) mais ignoré.
        if annee.len() == 4
            && annee.chars().all(|c| c.is_ascii_digit())
            && mois.len() == 2
            && mois.chars().all(|c| c.is_ascii_digit())
        {
            Some(format!("{annee}-{mois}"))
        } else {
            None
        }
    };
    let mut mois: Vec<String> = fichiers
        .iter()
        .filter_map(|f| mois_fichier(&f.chemin))
        .collect();
    mois.sort();
    mois.dedup();

    let accord = |n: usize| if n > 1 { "s" } else { "" };
    if let Some(premier) = mois.first() {
        let n = fichiers.len();
        if mois.len() == 1 {
            format!(
                "ledger: {premier} — saisie/édition ({n} fichier{})",
                accord(n)
            )
        } else {
            format!(
                "ledger: {} → {} — saisie/édition ({} fichier{})",
                premier,
                mois.last().unwrap_or(premier),
                n,
                accord(n)
            )
        }
    } else if fichiers.iter().any(|f| f.chemin.starts_with("budgets/")) {
        let n = fichiers.len();
        format!("ledger: budgets — édition ({n} fichier{})", accord(n))
    } else {
        let n = fichiers.len();
        format!("ledger: mise à jour ({n} fichier{})", accord(n))
    }
}
