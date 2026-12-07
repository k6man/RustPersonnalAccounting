//! Écriture transactionnelle du ledger : append canonique, remplacement/
//! suppression par **span exact**, écriture **atomique**.
//!
//! Conventions :
//! - Un bloc de transaction = une transaction, jamais de re-sérialisation du
//!   fichier entier (commentaires et mise en forme de l'utilisateur préservés).
//! - Le texte du bloc est produit par `rustledger_core::format`
//!   (`FormatConfig::default()`), ce qui le rend canonique et stable.
//! - Insertion datée : le bloc est inséré avant la première ligne commençant
//!   par une date ISO strictement supérieure (ordre stable, fichier trié).
//! - Les fichiers mensuels (`transactions/AAAA/MM.beancount`) sont créés à la
//!   volée ; `main.beancount` inclut des globs par année et n'est modifié que
//!   pour ajouter l'include d'une année nouvelle, dans la même mutation.
//! - Toute mutation est vérifiée **avant** application : les fichiers lus par
//!   le ledger (`.beancount`, `.bean`, `.toml`, fichiers sans extension) sont
//!   copiés dans un scratch temporaire — jamais `.git`, les caches ni les
//!   pièces jointes, jamais les liens symboliques — l'écriture est jouée là,
//!   et le chargement complet doit être sans erreur ; sinon refus
//!   (l'utilisateur n'a rien à défaire). Puis écriture réelle atomique
//!   (temporaire + rename) et revalidation du ledger réel.
//! - Les spans du [`Snapshot`] ne valent que pour les octets **chargés** :
//!   chaque réécriture vérifie l'empreinte du bloc et refuse un fichier
//!   modifié entre-temps (plutôt que de couper au mauvais octet).
//! - Les mutations multi-fichiers sont tout-ou-rien : tous les temporaires
//!   sont préparés avant le premier rename, les originaux sauvegardés, et
//!   restaurés si un rename ou la revalidation échoue.
//! - Une même cible ne reçoit qu'un patch par mutation : les patches qui
//!   visent le même fichier sont composés, jamais appliqués au contenu disque
//!   (sinon le second écrase le premier).
//! - Verrou `.write.lock` (rename/mtime, anti-stale) : deux processus ne
//!   peuvent pas écrire en même temps (GUI + éditeur externe + hook). La
//!   reprise d'un verrou périmé passe par un rename atomique : un seul
//!   processus peut le reprendre.

use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustledger_core::format::{FormatConfig, format_directives};
use rustledger_core::{Directive, NaiveDate, Transaction};
use rustledger_loader::{ErrorSeverity, LedgerError};

use crate::error::CoreError;
use crate::snapshot::Snapshot;

pub const TRANSACTIONS_DIR: &str = "transactions";
const LOCK_FILE: &str = ".write.lock";
const LOCK_ATTEMPTS: usize = 60;
const LOCK_RETRY_MS: u64 = 50;
const LOCK_STALE_SECS: u64 = 120;

/// Fichier mensuel cible d'une transaction datée,
/// `…/ledger/transactions/YYYY/MM.beancount`.
#[must_use]
pub fn monthly_file(main: &Path, date: NaiveDate) -> PathBuf {
    let root = main.parent().unwrap_or_else(|| Path::new("."));
    root.join(TRANSACTIONS_DIR)
        .join(date.year().to_string())
        .join(format!("{:02}.beancount", date.month()))
}

/// Ajoute une transaction (bloc canonique) dans le bon fichier mensuel,
/// au bon ordre de date, après validation sur copie. Retourne le
/// [`Snapshot`] rechargé du ledger.
pub fn append_transaction(snapshot: &Snapshot, txn: &Transaction) -> Result<Snapshot, CoreError> {
    append_transactions(snapshot, std::slice::from_ref(txn))
}

/// Ajoute **plusieurs** transactions en **une seule** mutation : un verrou,
/// une pré-vérification sur copie scratch (tout le lot joué d'un coup), une
/// écriture atomique par fichier mensuel touché, une revalidation.
///
/// Tout-ou-rien : si une transaction rend le ledger invalide, **aucune**
/// n'est écrite. Une boucle d'[`append_transaction`] laisserait au contraire
/// les premières lignes sur disque avant de refuser la suivante.
pub fn append_transactions(
    snapshot: &Snapshot,
    txns: &[Transaction],
) -> Result<Snapshot, CoreError> {
    if txns.is_empty() {
        return Err(CoreError::Writer("aucune transaction à écrire".to_string()));
    }
    let main = snapshot.main.clone();

    // Regroupement par fichier mensuel : une seule écriture par fichier, les
    // blocs y sont insérés triés par date (ordre stable pour les dates égales).
    let mut groupes: Vec<(PathBuf, Vec<&Transaction>)> = Vec::new();
    for txn in txns {
        let cible = monthly_file(&main, txn.date);
        match groupes.iter_mut().find(|(fichier, _)| fichier == &cible) {
            Some((_, lot)) => lot.push(txn),
            None => groupes.push((cible, vec![txn])),
        }
    }

    let mut changes: Vec<FileChange<'_>> = groupes
        .into_iter()
        .map(|(cible, lot)| {
            FileChange::new(cible, move |ancien| {
                let mut texte = ancien.to_string();
                for txn in lot {
                    texte = insert_block(&texte, txn, entete_mensuel(txn.date));
                }
                Ok(Some(texte))
            })
        })
        .collect();

    // Include des mois écrits : un fichier mensuel hors globs ne serait jamais
    // relu (transaction annoncée écrite mais invisible et non validée). Le
    // patch est sans effet quand le mois est déjà couvert.
    let dates: Vec<NaiveDate> = txns.iter().map(|txn| txn.date).collect();
    changes.push(FileChange::new(main.clone(), move |ancien| {
        Ok(Some(avec_includes_transactions(ancien, &dates)))
    }));

    edit_ledger_files(&main, changes)
}

/// Texte de `main.beancount` où le mois de chaque date est inclus (aucun
/// changement quand il l'est déjà).
fn avec_includes_transactions(ancien: &str, dates: &[NaiveDate]) -> String {
    let mut texte = ancien.to_string();
    let mut vus: Vec<(i16, i8)> = Vec::new();
    for date in dates {
        let cle = (date.year(), date.month());
        if vus.contains(&cle) {
            continue;
        }
        vus.push(cle);
        if let Some(nouveau) = ensure_transactions_include(&texte, cle.0, cle.1) {
            texte = nouveau;
        }
    }
    texte
}

/// Chemin entre guillemets d'une ligne `include "…"` : espaces multiples,
/// indentation et commentaire de fin de ligne tolérés.
pub(crate) fn include_cible(line: &str) -> Option<&str> {
    let reste = line.trim().strip_prefix("include")?;
    if !reste.starts_with([' ', '\t']) {
        return None;
    }
    let reste = reste.trim_start().strip_prefix('"')?;
    let fin = reste.find('"')?;
    Some(&reste[..fin])
}

/// Ce qu'un include de transactions couvre réellement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CouvertureTx {
    /// `transactions/*/*.beancount`
    ToutesAnnees,
    /// `transactions/AAAA/*.beancount`
    Annee(i16),
    /// `transactions/AAAA/MM.beancount`
    Mois(i16, i8),
}

/// Couverture d'un include de transactions, `None` pour tout autre include.
fn couverture_include(chemin: &str) -> Option<CouvertureTx> {
    let mut parties = chemin.split('/');
    if parties.next() != Some(TRANSACTIONS_DIR) {
        return None;
    }
    let annee = parties.next()?;
    let fichier = parties.next()?;
    if parties.next().is_some() {
        return None;
    }
    if annee == "*" {
        return (fichier == "*.beancount").then_some(CouvertureTx::ToutesAnnees);
    }
    let annee: i16 = annee.parse().ok()?;
    if fichier == "*.beancount" {
        return Some(CouvertureTx::Annee(annee));
    }
    let mois: i8 = fichier.strip_suffix(".beancount")?.parse().ok()?;
    if !(1..=12).contains(&mois) {
        return None;
    }
    Some(CouvertureTx::Mois(annee, mois))
}

/// Ligne d'include qui rend `AAAA/MM` lisible : le fichier mensuel exact quand
/// l'année n'est couverte que par des includes de fichiers précis (un glob
/// chargerait deux fois les mois déjà inclus), le glob d'année sinon.
fn transactions_include(annee: i16, mois: Option<i8>) -> String {
    match mois {
        Some(mois) => format!("include \"{TRANSACTIONS_DIR}/{annee}/{mois:02}.beancount\""),
        None => format!("include \"{TRANSACTIONS_DIR}/{annee}/*.beancount\""),
    }
}

/// Garantit que `AAAA/MM` est lisible par `main.beancount` : `None` quand un
/// include le couvre déjà (fichier exact, glob d'année ou glob toutes années),
/// sinon la ligne d'include à insérer (triée parmi les includes de
/// transactions).
fn ensure_transactions_include(old: &str, annee: i16, mois: i8) -> Option<String> {
    let mut includes: Vec<(usize, i16)> = Vec::new();
    let mut mois_explicites = false;
    let mut dernier_include = None;
    for (index, line) in old.lines().enumerate() {
        let Some(chemin) = include_cible(line) else {
            continue;
        };
        dernier_include = Some(index);
        match couverture_include(chemin) {
            None => {}
            Some(CouvertureTx::ToutesAnnees) => return None,
            Some(CouvertureTx::Annee(annee_incluse)) => {
                if annee_incluse == annee {
                    return None;
                }
                includes.push((index, annee_incluse));
            }
            Some(CouvertureTx::Mois(annee_incluse, mois_inclus)) => {
                if annee_incluse == annee && mois_inclus == mois {
                    return None;
                }
                if annee_incluse == annee {
                    mois_explicites = true;
                }
                includes.push((index, annee_incluse));
            }
        }
    }

    let ligne = transactions_include(annee, mois_explicites.then_some(mois));
    let position = includes
        .iter()
        .find(|(_, incluse)| *incluse > annee)
        .map(|(index, _)| *index)
        .or_else(|| includes.last().map(|(index, _)| index + 1))
        .or_else(|| dernier_include.map(|index| index + 1))
        .unwrap_or_else(|| old.lines().count());
    Some(insert_line(old, position, &ligne))
}

/// Insère `ligne` à `position` (index de ligne) en conservant le newline final.
fn insert_line(old: &str, position: usize, ligne: &str) -> String {
    let mut lignes: Vec<&str> = old.lines().collect();
    if position >= lignes.len() {
        lignes.push(ligne);
    } else {
        lignes.insert(position, ligne);
    }
    let mut out = lignes.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

/// Remplace la transaction à l'index d'entrée donné par `new_txn`.
///
/// Même date : remplacement **sur place** (span exact). Autre date : retrait
/// **et** réinsertion triée appliqués en **une seule mutation** (une
/// pré-vérification scratch, des écritures atomiques groupées — plus de
/// fenêtre de crash où la transaction serait supprimée sans jamais être
/// réécrite, ni double coût de précheck).
pub fn replace_transaction(
    snapshot: &Snapshot,
    index: usize,
    new_txn: &Transaction,
) -> Result<Snapshot, CoreError> {
    let old = snapshot
        .transaction(index)
        .ok_or(CoreError::NoSource(index))?;
    if old.date == new_txn.date {
        // Remplacement sur place : même span, même fichier. Le corps de
        // l'ancien bloc est remplacé (salé), pas concaténé.
        let main = snapshot.main.clone();
        let (_, span) = snapshot.span_of(index)?;
        let source = snapshot.source_of(index)?;
        let target = source.file;
        let fichier = target.clone();
        let empreinte = snapshot.empreinte_of(index);
        let block = canonical_block(new_txn);
        mutate(&main, target, move |old_text| {
            Ok(Some(rewrite_span(
                old_text,
                span,
                empreinte,
                &fichier,
                |_, _old, after| format!("{block}\n{after}"),
            )?))
        })
    } else {
        // Changement de date : l'ordre de tri doit être rétabli.
        let main = snapshot.main.clone();
        let (_, span) = snapshot.span_of(index)?;
        let source = snapshot.source_of(index)?;
        let bloc_nouveau = canonical_block(new_txn);
        let iso = new_txn.date.to_string();
        let header = entete_mensuel(new_txn.date);
        let cible_ancienne = source.file;
        let cible_nouvelle = monthly_file(&main, new_txn.date);

        // Comparaison **canonisée** : la source map peut stocker des chemins
        // canoniques (macOS : /var → /private/var) pendant que `monthly_file`
        // est construit sur le chemin tel que chargé — sans canonisation,
        // un changement de jour dans le même mois serait traité comme
        // deux fichiers distincts et les deux patches s'écraseraient.
        if canonize(&cible_ancienne) == canonize(&cible_nouvelle) {
            // Changement de jour dans le même mois : un seul patch composé
            // (retrait du bloc puis insertion à la nouvelle place).
            let fichier = cible_ancienne.clone();
            let empreinte = snapshot.empreinte_of(index);
            mutate(&main, cible_ancienne, move |old_text| {
                let retire = rewrite_span(old_text, span, empreinte, &fichier, |_, _, after| {
                    after.to_string()
                })?;
                Ok(Some(insert_sorted(
                    &retire,
                    &bloc_nouveau,
                    &iso,
                    Some(&header),
                )))
            })
        } else {
            // Changement de mois : deux fichiers patchés et pré-vérifiés
            // ensemble (`edit_ledger_files` — cibles distinctes, patches
            // indépendants appliqués sous le même verrou). L'include de la
            // nouvelle année fait partie de la même mutation.
            let date_nouvelle = new_txn.date;
            let empreinte = snapshot.empreinte_of(index);
            let cible_ancienne_message = cible_ancienne.clone();
            let mut changes = vec![
                FileChange::new(cible_ancienne, move |old_text| {
                    Ok(Some(rewrite_span(
                        old_text,
                        span,
                        empreinte,
                        &cible_ancienne_message,
                        |_, _, after| after.to_string(),
                    )?))
                }),
                FileChange::new(cible_nouvelle, move |old_text| {
                    Ok(Some(insert_sorted(
                        old_text,
                        &bloc_nouveau,
                        &iso,
                        Some(&header),
                    )))
                }),
            ];
            changes.push(FileChange::new(main.clone(), move |ancien| {
                Ok(Some(avec_includes_transactions(ancien, &[date_nouvelle])))
            }));
            edit_ledger_files(&main, changes)
        }
    }
}

/// Supprime la transaction à l'index d'entrée donné (span exact,
/// lignes vides en excès normalisées).
pub fn remove_transaction(snapshot: &Snapshot, index: usize) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();
    let (_, span) = snapshot.span_of(index)?;
    let source = snapshot.source_of(index)?;
    let target = source.file;
    let fichier = target.clone();
    let empreinte = snapshot.empreinte_of(index);
    mutate(&main, target, move |old_text| {
        Ok(Some(rewrite_span(
            old_text,
            span,
            empreinte,
            &fichier,
            |_, _, after| after.to_string(),
        )?))
    })
}

// ------------------------------------------------------------------ canonique ---

/// Texte canonique d'une transaction (bloc autonome ; le formateur termine
/// par un saut de ligne, que `insert_sorted` normalise).
pub fn canonical_block(txn: &Transaction) -> String {
    canonical_directive_block(&Directive::Transaction(txn.clone()))
}

/// Texte canonique de n'importe quelle directive simple (une `custom "budget"`
/// par exemple) — bloc autonome pour `open`/`balance`/`custom`, saut de ligne
/// final inclus (normalisé par l'insertion).
pub fn canonical_directive_block(directive: &Directive) -> String {
    format_directives([directive.clone()].iter(), &write_config())
}

/// Édition générique d'un fichier du ledger, avec **toutes** les garanties du
/// writer (verrou, pré-vérification scratch, atomique, revalidation) : `patch`
/// reçoit le contenu actuel et renvoie le nouveau (`Ok(None)` = refus).
/// C'est le point d'extension des writers spécialisés (budgets au jalon 3).
pub fn edit_ledger_file(
    main: &Path,
    target: PathBuf,
    patch: impl FnOnce(&str) -> Result<Option<String>, CoreError>,
) -> Result<Snapshot, CoreError> {
    mutate(main, target, patch)
}

/// Insère `block` (texte déjà canonique) dans `old` avant la première ligne
/// datée ISO strictement supérieure à `iso` ; `header` sert si le fichier est
/// vide ou absent. Public pour les writers spécialisés (budgets).
///
/// Espacement canonique garanti : exactement une ligne vide entre deux blocs
/// et un seul saut de ligne final, quel que soit l'état d'arrivée du fichier
/// et le nombre d'insertions successives (le formateur termine déjà le bloc
/// par `\n` : l'insertion n'ajoute pas de saut supplémentaire).
pub fn insert_sorted(old: &str, block: &str, iso: &str, header: Option<&str>) -> String {
    // Le formateur rustledger termine sa sortie par `\n` : le bloc est ramené
    // à « sans saut final » pour que l'insertion maîtrise seule l'espacement
    // (sinon deux lignes vides entre blocs et un `\n\n` final).
    let block = block.trim_end_matches('\n');
    if old.trim().is_empty() {
        let mut out = String::new();
        if let Some(header) = header {
            out.push_str(header.trim_end_matches('\n'));
            if !out.is_empty() {
                out.push_str("\n\n");
            }
        }
        out.push_str(block);
        out.push('\n');
        return out;
    }

    let pos = find_insertion_byte(old, iso);
    let (before, after) = old.split_at(pos);
    let mut out = String::with_capacity(old.len() + block.len() + 4);
    out.push_str(before);
    // Séparation avec le bloc précédent : une ligne vide, ni plus ni moins.
    if !before.is_empty() {
        match before.bytes().rev().take_while(|&b| b == b'\n').count() {
            0 => out.push_str("\n\n"),
            1 => out.push('\n'),
            _ => {}
        }
    }
    out.push_str(block);
    out.push('\n');
    // Séparation avec le bloc suivant (ou fin de fichier : un seul `\n`).
    if !after.is_empty() {
        out.push('\n');
    }
    out.push_str(after);
    out
}

fn write_config() -> FormatConfig {
    FormatConfig::default()
}

/// Texte d'en-tête d'un fichier mensuel non encore créé.
fn entete_mensuel(date: NaiveDate) -> String {
    let iso = date.to_string();
    let month = &iso[..7];
    format!("# Transactions {month} — créé automatiquement. Un bloc = une transaction.\n")
}

/// Insère le bloc canonique avant la première ligne-caractère de date >
/// strictement supérieure à la date de la transaction (ordre stable).
fn insert_block(old: &str, txn: &Transaction, header: String) -> String {
    insert_sorted(
        old,
        &canonical_block(txn),
        &txn.date.to_string(),
        Some(&header),
    )
}

/// Décalage d'octet du point d'insertion : avant la première ligne dont les
/// 10 premiers caractères forment une date ISO vide? > `iso`. Aucune ligne
/// de métadonnée (indentée) n'est prise pour une ligne-directive.
fn find_insertion_byte(text: &str, iso: &str) -> usize {
    let bytes = text.as_bytes();
    let mut line_start = 0;
    for (idx, ch) in bytes.iter().enumerate() {
        if *ch == b'\n' {
            if let Some(d) = line_iso(&bytes[line_start..idx])
                && d > iso
            {
                return line_start;
            }
            line_start = idx + 1;
        }
    }
    if let Some(d) = line_iso(&bytes[line_start..])
        && d > iso
    {
        return line_start;
    }
    text.len()
}

/// Les 10 premiers caractères de `line` (sans le "\n final) forment-ils
/// une date ISO probable ("2026-03-26 suivi d'un séparateur ou non-alphanum")?
fn line_iso(line: &[u8]) -> Option<&str> {
    if line.len() < 10 {
        return None;
    }
    let digits = |s: &[u8]| s.iter().all(u8::is_ascii_digit);
    if !digits(&line[..4]) || line[4] != b'-' || !digits(&line[5..7]) {
        return None;
    }
    if line[7] != b'-' || !digits(&line[8..10]) {
        return None;
    }
    // Le 11e caractère, s'il existe, doit être un séparateur (une donnée
    // "2026-01-02…" ne doit jamais se confondre avec une ligne-directive).
    if line.len() > 10 && line[10].is_ascii_alphanumeric() {
        return None;
    }
    std::str::from_utf8(&line[..10]).ok()
}

// ------------------------------------------------------------ span rewrite ---

/// Découpe `old` au **bloc logique** d'une directive : (avant, corps avec son
/// newline final, suite).
///
/// Le span du parseur s'étend du début de la directive **au début de la
/// suivante** (parité beancount : il avale les lignes vides et commentaires
/// de queue). Le corps est donc recalé ici sur la directive elle-même :
/// première ligne + lignes indentées (postings, métadonnées), en s'arrêtant
/// à une ligne vide, un commentaire (`#`/`;`) ou une nouvelle directive.
/// Les commentaires de queue restent dans la suite — jamais perdus.
pub fn split_directive_block(old: &str, span: rustledger_parser::Span) -> (usize, &str, &str) {
    let bytes = old.as_bytes();
    let start = span.start().min(bytes.len());
    let first_nl = old[start..]
        .find('\n')
        .map_or(bytes.len(), |i| start + i + 1);
    let mut end = first_nl;

    // Continuations : lignes indentées non vides qui ne sont pas des
    // commentaires autonomes.
    let mut cursor = end;
    while cursor < bytes.len() {
        let line_end = old[cursor..]
            .find('\n')
            .map_or(bytes.len(), |i| cursor + i + 1);
        let line = old[cursor..line_end].trim_end();
        if line.is_empty() {
            break;
        }
        let stripped = line.trim_start();
        let first = stripped.as_bytes()[0];
        if first == b'#' || first == b';' {
            break; // commentaire autonome → hors bloc
        }
        if !line.starts_with([' ', '\t']) {
            break; // nouvelle directive (colonne 0)
        }
        end = line_end;
        cursor = line_end;
    }

    (start, &old[start..end], &old[end..])
}

/// Remplace le bloc couvert par `span` : `f` reçoit (début du bloc, corps
/// logique du bloc, suite) et renvoie le nouveau texte de `corps + suite` ; le
/// texte **avant** le bloc est conservé tel quel.
///
/// L'empreinte enregistrée au chargement est vérifiée avant de couper : les
/// offsets du `Snapshot` ne valent que pour les octets lus. Un fichier modifié
/// entre-temps (éditeur, `git checkout`, watcher en retard) est refusé, jamais
/// mutilé au mauvais endroit.
fn rewrite_span(
    old: &str,
    span: rustledger_parser::Span,
    empreinte: Option<u64>,
    fichier: &Path,
    f: impl FnOnce(usize, &str, &str) -> String,
) -> Result<String, CoreError> {
    let (start, body, after) = split_directive_block(old, span);
    if let Some(attendue) = empreinte {
        let mut hash = DefaultHasher::new();
        body.hash(&mut hash);
        if hash.finish() != attendue {
            return Err(CoreError::Writer(format!(
                "{} a changé depuis le chargement — rechargez avant d'écrire",
                fichier.display()
            )));
        }
    }
    let result = f(start, body, after);
    Ok(collapse_blank_runs(&format!("{}{result}", &old[..start])))
}

/// Réduit les triplets+ de lignes vides à une seule ligne vide (post-removal).
fn collapse_blank_runs(text: &str) -> String {
    let mut out = text.to_string();
    while out.contains("\n\n\n") {
        out = out.replace("\n\n\n", "\n\n");
    }
    out
}

// ------------------------------------------------------------ mutation core ---

/// Patch d'un fichier : contenu actuel → nouveau contenu (`Ok(None)` = refus).
pub type PatchFn<'a> = Box<dyn FnOnce(&str) -> Result<Option<String>, CoreError> + 'a>;

/// Un changement de fichier du ledger : cible + patch.
pub struct FileChange<'a> {
    pub target: PathBuf,
    pub patch: PatchFn<'a>,
}

impl<'a> FileChange<'a> {
    pub fn new(
        target: PathBuf,
        patch: impl FnOnce(&str) -> Result<Option<String>, CoreError> + 'a,
    ) -> Self {
        Self {
            target,
            patch: Box::new(patch),
        }
    }
}

/// Applique une mutation sur **plusieurs** fichiers du ledger d'un seul coup,
/// *avec garantie* : verrou → pré-vérification sur copie scratch (toutes les
/// mutations jouées ensemble) → écritures atomiques → revalidation du ledger
/// réel. Atomicité logique : si un fichier échoue, rien n'est écrit.
///
/// Une même cible ne reçoit qu'**un seul** patch final : quand deux patches
/// visent le même fichier (retrait d'une transaction de `main.beancount` puis
/// ajout de l'include de sa nouvelle année), le second s'applique au texte
/// produit par le premier — jamais au contenu disque, qu'il écraserait.
pub fn edit_ledger_files(main: &Path, changes: Vec<FileChange<'_>>) -> Result<Snapshot, CoreError> {
    with_ledger_lock(main, || {
        struct Cible {
            chemin: PathBuf,
            canonique: PathBuf,
            original: String,
            contenu: String,
        }

        let mut cibles: Vec<Cible> = Vec::with_capacity(changes.len());
        for change in changes {
            let FileChange { target, patch } = change;
            let canonique = canonize(&target);
            let index = match cibles.iter().position(|c| c.canonique == canonique) {
                Some(index) => index,
                None => {
                    let original = match fs::read_to_string(&target) {
                        Ok(text) => text,
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                        Err(e) => return Err(CoreError::Io(e)),
                    };
                    cibles.push(Cible {
                        chemin: target,
                        canonique,
                        original: original.clone(),
                        contenu: original,
                    });
                    cibles.len() - 1
                }
            };
            let cible = &mut cibles[index];
            let Some(contenu) = patch(&cible.contenu)? else {
                return Err(CoreError::Writer("aucun changement à écrire".to_string()));
            };
            cible.contenu = contenu;
        }

        // Patchs sans effet (include déjà présent, contenu identique) : ne pas
        // réécrire le fichier (mtime, diff git).
        let updated: Vec<(PathBuf, String)> = cibles
            .into_iter()
            .filter(|c| c.contenu != c.original)
            .map(|c| (c.chemin, c.contenu))
            .collect();

        // 1. Pré-vérification sur copie scratch : l'écriture ne se joue que
        //    si le ledger est valide *avec* toutes les mutations. Seules les
        //    erreurs fatales *nouvelles* comptent (un diagnostic préexistant
        //    ne verrouille pas le ledger).
        let (racine, baseline_fatal) = precheck_with(main, &updated)?;

        // 2. Écritures réelles : tous les temporaires d'abord (un refus de
        //    permission n'a encore touché aucun fichier), puis renommage
        //    groupé, avec sauvegarde des originaux pour revenir en arrière.
        let mut prepares: Vec<(PathBuf, PathBuf, Option<PathBuf>)> =
            Vec::with_capacity(updated.len());
        for (target, content) in &updated {
            match preparer_ecriture(target, content.as_bytes()) {
                Ok((tmp, sauvegarde)) => prepares.push((target.clone(), tmp, sauvegarde)),
                Err(e) => {
                    for (_, tmp, sauvegarde) in &prepares {
                        let _ = fs::remove_file(tmp);
                        if let Some(bak) = sauvegarde {
                            let _ = fs::remove_file(bak);
                        }
                    }
                    return Err(e);
                }
            }
        }
        renommer_tout(&prepares)?;

        // 3. Revalidation réelle : une erreur fatale *nouvelle* annule tout
        //    et restaure les fichiers déjà remplacés.
        let replay = match Snapshot::load(main) {
            Ok(snapshot) => snapshot,
            Err(e) => {
                restaurer(&prepares);
                return Err(e);
            }
        };
        let replay_fatal: HashSet<CleDiagnostic> = replay
            .errors()
            .iter()
            .filter(|e| e.severity == ErrorSeverity::Error)
            .map(|e| CleDiagnostic::new(e, &racine))
            .collect();
        let nouveaux: Vec<CleDiagnostic> =
            replay_fatal.difference(&baseline_fatal).cloned().collect();
        if !nouveaux.is_empty() {
            restaurer(&prepares);
            return Err(CoreError::Writer(format!(
                "ledger invalide après écriture : {}",
                nouveaux
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" | ")
            )));
        }
        nettoyer_sauvegardes(&prepares);
        Ok(replay)
    })
}

/// Applique une mutation sur un seul fichier (cas le plus courant).
fn mutate(
    main: &Path,
    target: PathBuf,
    patch: impl FnOnce(&str) -> Result<Option<String>, CoreError>,
) -> Result<Snapshot, CoreError> {
    edit_ledger_files(main, vec![FileChange::new(target, patch)])
}

/// Canonisation robuste : fichier existant → canonisé ; sinon, le plus
/// proche **ancêtre existant** est canonisé et le reste du chemin est
/// ré-ajouté (cas des fichiers mensuels et du répertoire d'une nouvelle
/// année, qui n'existent pas encore).
///
/// Le répertoire courant tient lieu d'ancêtre quand la remontée atteint un
/// chemin sans composant (`main.beancount` désigné en relatif) : sans cela,
/// le chemin restait relatif et la pré-vérification refusait l'écriture comme
/// « cible hors ledger ».
fn canonize(path: &Path) -> PathBuf {
    if let Ok(p) = path.canonicalize() {
        return p;
    }
    let mut restants = Vec::new();
    let mut courant = path;
    while let Some(parent) = courant.parent() {
        restants.push(courant.file_name().unwrap_or_default().to_os_string());
        let base_src = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        if let Ok(mut base) = base_src.canonicalize() {
            for nom in restants.iter().rev() {
                base.push(nom);
            }
            return base;
        }
        courant = parent;
    }
    path.to_path_buf()
}

/// Clé de comparaison d'un diagnostic de validation (code + emplacement +
/// message). Serv à ne bloquer une écriture que si elle introduit une erreur
/// fatale *nouvelle* par rapport à l'état initial du ledger : un diagnostic
/// préexistant (warning ou erreur fatale déjà présente) ne doit pas verrouiller
/// le ledger définitivement.
///
/// Le numéro de ligne est **exclu** de la comparaison : insérer des lignes
/// avant une assertion décale ses numéros de ligne sans changer le fond de
/// l'erreur, ce qui ne doit pas compter comme une erreur "nouvelle".
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct CleDiagnostic {
    code: String,
    fichier: Option<String>,
    message: String,
}

impl CleDiagnostic {
    /// Diagnostic comparable entre le ledger réel et sa copie scratch : le
    /// fichier est exprimé **relativement à la racine du ledger** (jamais le
    /// chemin du scratch, qui empêcherait tout diagnostic préexistant de
    /// s'annuler).
    fn new(e: &LedgerError, racine: &Path) -> Self {
        Self {
            code: e.code.clone(),
            fichier: e.location.as_ref().map(|l| chemin_relatif(&l.file, racine)),
            message: e.message.clone(),
        }
    }
}

/// Chemin relatif à la racine du ledger, séparateurs normalisés ; le chemin
/// absolu reste utilisé pour un fichier hors racine.
fn chemin_relatif(fichier: &Path, racine: &Path) -> String {
    let racine_canonique = racine
        .canonicalize()
        .unwrap_or_else(|_| racine.to_path_buf());
    let fichier_canonique = fichier
        .canonicalize()
        .unwrap_or_else(|_| fichier.to_path_buf());
    fichier_canonique
        .strip_prefix(&racine_canonique)
        .map(|relatif| relatif.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| fichier.display().to_string())
}

impl fmt::Display for CleDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code)?;
        if let Some(fichier) = &self.fichier {
            write!(f, " @ {fichier}")?;
        }
        write!(f, ": {}", self.message)
    }
}

/// Pré-vérification : copie du répertoire ledger dans un scratch, application
/// de **tous** les changements sur la copie, chargement complet → `Ok(())`
/// seulement si l'écriture n'introduit aucune erreur fatale *nouvelle*.
///
/// Un diagnostic préexistant (warning ou erreur fatale déjà présent dans le
/// ledger réel) ne bloque pas la mutation : seules les erreurs fatales qui
/// apparaissent à la suite de l'écriture sont rédhibitoires. Cela évite qu'un
/// warning sans rapport avec l'écriture ne verrouille définitivement le ledger.
fn precheck_with(
    main: &Path,
    updated: &[(PathBuf, String)],
) -> Result<(PathBuf, HashSet<CleDiagnostic>), CoreError> {
    // Canonisation (macOS : /var est un symlink vers /private/var, le loader
    // peut stocker les chemins canoniques) — sans canonisation, strip_prefix
    // échoue sur des chemins équivalents écrits différemment.
    let main = main.canonicalize().unwrap_or_else(|_| main.to_path_buf());
    let root = main
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let scratch = temp_dir("rpa-precheck");
    fs::create_dir_all(&scratch)?;
    let outcome = (|| -> Result<(PathBuf, HashSet<CleDiagnostic>), CoreError> {
        // Baseline du ledger avant mutation : seules les erreurs fatales
        // préexistantes sont tolérées par la suite.
        let baseline = Snapshot::load(&main)?;
        let baseline_fatal: HashSet<CleDiagnostic> = baseline
            .errors()
            .iter()
            .filter(|e| e.severity == ErrorSeverity::Error)
            .map(|e| CleDiagnostic::new(e, &root))
            .collect();

        let copy_root = scratch.join("ledger");
        copy_tree(&root, &copy_root)?;
        for (target, content) in updated {
            let target = canonize(target);
            let rel = target
                .strip_prefix(&root)
                .map_err(|e| CoreError::Writer(format!("cible hors ledger : {e}")))?;
            let scratch_target = copy_root.join(rel);
            if let Some(parent) = scratch_target.parent() {
                fs::create_dir_all(parent)?;
            }
            // Un contenu vide laisse un fichier vide, comme l'écriture réelle
            // (supprimer le fichier du scratch ferait échouer un include
            // explicite qui, lui, continuera de le trouver vide sur disque).
            fs::write(&scratch_target, content)?;
        }
        let copy_main = copy_root.join(
            main.file_name()
                .ok_or_else(|| CoreError::Writer("main sans nom".to_string()))?,
        );
        let copy = Snapshot::load(&copy_main)?;
        let copy_fatal: HashSet<CleDiagnostic> = copy
            .errors()
            .iter()
            .filter(|e| e.severity == ErrorSeverity::Error)
            .map(|e| CleDiagnostic::new(e, &copy_root))
            .collect();
        let nouveaux: Vec<CleDiagnostic> =
            copy_fatal.difference(&baseline_fatal).cloned().collect();
        if !nouveaux.is_empty() {
            return Err(CoreError::Writer(format!(
                "l'écriture invaliderait le ledger (nouvelle(s) erreur(s) fatale(s)) : {}",
                nouveaux
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" | ")
            )));
        }
        Ok((root, baseline_fatal))
    })();
    let _ = fs::remove_dir_all(&scratch);
    outcome
}

/// Copie récursive des seuls fichiers utiles au chargement du ledger.
///
/// Sont ignorés : le verrou, `.git`, les caches rledger et les temporaires ;
/// sont copiés : `.beancount`, `.bean`, `.toml` et les fichiers sans extension
/// (options, prices). Les pièces jointes et les liens symboliques ne sont
/// jamais suivis (un lien vers un ancêtre ferait récurser sans fin).
fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let type_entree = entry.file_type()?;
        if type_entree.is_symlink() {
            continue;
        }
        let name = entry.file_name();
        let nom = name.to_string_lossy();
        if nom == LOCK_FILE || nom == ".git" || nom.ends_with(".cache") || nom.contains(".tmp-") {
            continue;
        }
        let target = dst.join(&name);
        if type_entree.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if type_entree.is_file() && fichier_du_ledger(&nom) {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Fichier lu par le loader : sources beancount, configuration et fichiers
/// sans extension (options, prices). Tout le reste (PDF, images, archives) est
/// une pièce jointe, inutile à la pré-vérification.
fn fichier_du_ledger(nom: &str) -> bool {
    match Path::new(nom).extension().and_then(|e| e.to_str()) {
        None => true,
        Some(ext) => matches!(
            ext.to_ascii_lowercase().as_str(),
            "beancount" | "bean" | "toml"
        ),
    }
}

/// Prépare l'écriture d'un fichier sans toucher la cible : temporaire
/// synchronisé dans le répertoire cible + sauvegarde de l'original (lien dur,
/// sinon copie). Tous les temporaires sont préparés avant le premier rename,
/// pour qu'un refus de permission n'ait encore modifié aucun fichier.
fn preparer_ecriture(target: &Path, bytes: &[u8]) -> Result<(PathBuf, Option<PathBuf>), CoreError> {
    let dir = target.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir)?;
    let nom = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("ledger");
    let tmp = dir.join(format!(".{nom}.tmp-{}", nanos()));
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    let sauvegarde = if target.exists() {
        let bak = dir.join(format!(".{nom}.bak-{}", nanos()));
        if fs::hard_link(target, &bak).is_err()
            && let Err(e) = fs::copy(target, &bak)
        {
            let _ = fs::remove_file(&tmp);
            return Err(CoreError::Io(e));
        }
        Some(bak)
    } else {
        None
    };
    Ok((tmp, sauvegarde))
}

/// Renomme tous les temporaires préparés ; en cas d'échec, restaure les cibles
/// déjà remplacées et supprime les temporaires restants.
fn renommer_tout(prepares: &[(PathBuf, PathBuf, Option<PathBuf>)]) -> Result<(), CoreError> {
    for (index, (target, tmp, _)) in prepares.iter().enumerate() {
        if let Err(e) = fs::rename(tmp, target) {
            restaurer(&prepares[..index]);
            for (_, tmp, sauvegarde) in &prepares[index..] {
                let _ = fs::remove_file(tmp);
                if let Some(bak) = sauvegarde {
                    let _ = fs::remove_file(bak);
                }
            }
            return Err(CoreError::Io(e));
        }
    }
    Ok(())
}

/// Remet les cibles dans leur état d'avant la mutation.
fn restaurer(prepares: &[(PathBuf, PathBuf, Option<PathBuf>)]) {
    for (target, _, sauvegarde) in prepares.iter().rev() {
        match sauvegarde {
            Some(bak) => {
                let _ = fs::remove_file(target);
                let _ = fs::rename(bak, target);
            }
            None => {
                let _ = fs::remove_file(target);
            }
        }
    }
}

/// Retire temporaires et sauvegardes après une mutation réussie.
fn nettoyer_sauvegardes(prepares: &[(PathBuf, PathBuf, Option<PathBuf>)]) {
    for (_, tmp, sauvegarde) in prepares {
        let _ = fs::remove_file(tmp);
        if let Some(bak) = sauvegarde {
            let _ = fs::remove_file(bak);
        }
    }
}

/// Garde du verrou d'ecriture : supprime le fichier `.write.lock` a la drop,
/// meme en cas de panic dans la section critique. Sans cela, un panic
/// laisse le verrou orphelin et le nettoyage anti-stale n'intervient qu'au
/// bout de 120 s (demi-attente).
struct LedgerLock {
    path: PathBuf,
}

impl Drop for LedgerLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Exécute `body` sous le verrou d'écriture du ledger, en conservant le
/// résultat applicatif de `body` (pas de conversion `CoreError`). Destiné
/// aux chemins qui doivent sérialiser une validation et une écriture avec
/// les writers du ledger sans passer par eux — le commit de l'écran Git,
/// qui valide, indexe puis commite.
pub fn sous_verrou_ecriture<T>(main: &Path, body: impl FnOnce() -> T) -> Result<T, CoreError> {
    with_ledger_lock(main, || Ok(body()))
}

fn with_ledger_lock<T>(
    main: &Path,
    body: impl FnOnce() -> Result<T, CoreError>,
) -> Result<T, CoreError> {
    let root = main.parent().unwrap_or_else(|| Path::new("."));
    let lock_path = root.join(LOCK_FILE);
    for attempt in 0..LOCK_ATTEMPTS {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(mut file) => {
                let _ = writeln!(file, "{}", std::process::id());
                let _ = file.sync_all();
                // Le garde supprime le verrou a la fin de la section
                // critique, y compris en cas de panic.
                let _garde = LedgerLock {
                    path: lock_path.clone(),
                };
                return body();
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // Verrou périmé ? Les mtime de l'horloge murale servent de garde-fou.
                if attempt > LOCK_ATTEMPTS / 2
                    && let Ok(meta) = fs::metadata(&lock_path)
                    && let Ok(modified) = meta.modified()
                    && modified
                        .elapsed()
                        .map(|d| d > Duration::from_secs(LOCK_STALE_SECS))
                        .unwrap_or(false)
                {
                    reprendre_verrou_perime(&lock_path);
                }
                thread::sleep(Duration::from_millis(LOCK_RETRY_MS));
            }
            Err(e) => return Err(CoreError::Io(e)),
        }
    }
    Err(CoreError::Writer(format!(
        "ledger verrouillé (toujours {LOCK_FILE} après {} tentatives)",
        LOCK_ATTEMPTS
    )))
}

/// Reprise d'un verrou périmé, **atomique** : le verrou est renommé vers un
/// nom unique (un seul processus peut réussir ce rename) puis supprimé.
/// Un perdant obtient `NotFound` et se remet en attente : il ne peut donc
/// jamais supprimer le verrou frais du gagnant, ni celui d'un autre processus.
fn reprendre_verrou_perime(lock_path: &Path) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let poubelle = lock_path.with_file_name(format!(
        ".{LOCK_FILE}.perime-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    if fs::rename(lock_path, &poubelle).is_err() {
        return; // un autre processus a déjà repris le verrou
    }
    // Vérification après coup : si le verrou renommé s'avère frais (un autre
    // processus l'a remplacé entre la lecture du mtime et le rename), on le
    // remet en place au lieu de le supprimer. `hard_link` échoue quand un
    // verrou occupe déjà la place — on ne l'écrase jamais.
    let frais = fs::metadata(&poubelle)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map(|d| d <= Duration::from_secs(LOCK_STALE_SECS))
        .unwrap_or(false);
    if frais {
        let _ = fs::hard_link(&poubelle, lock_path);
    }
    let _ = fs::remove_file(&poubelle);
}

fn nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default()
}

fn temp_dir(prefix: &str) -> PathBuf {
    // Compteur atomique : les tests d'écriture tournent en parallèle dans le
    // même processus et l'horloge murale (résolution ~µs sur macOS) ne suffit
    // pas à distinguer deux appels simultanés (même PID, mêmes nanos).
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}-{}",
        std::process::id(),
        nanos(),
        seq
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Include d'année : inséré trié, jamais dupliqué, et pas ajouté quand
    /// l'année est déjà couverte (glob générique ou mention existante).
    #[test]
    fn include_annee_insere_trie_sans_doublon() {
        let main = concat!(
            "option \"title\" \"x\"\n",
            "include \"accounts.beancount\"\n",
            "include \"transactions/2025/*.beancount\"\n",
            "include \"transactions/2026/*.beancount\"\n",
        );

        let ajoute = ensure_transactions_include(main, 2024, 1).expect("include ajouté");
        assert!(
            ajoute.find("transactions/2024/*").expect("2024 présent")
                < ajoute.find("transactions/2025/*").expect("2025 présent"),
            "trié : {ajoute}"
        );
        assert_eq!(
            ajoute.matches("transactions/2024/*.beancount").count(),
            1,
            "un seul include : {ajoute}"
        );

        let ajoute = ensure_transactions_include(main, 2027, 1).expect("include ajouté");
        assert!(
            ajoute.find("transactions/2027/*").expect("2027 présent")
                > ajoute.find("transactions/2026/*").expect("2026 présent"),
            "trié : {ajoute}"
        );
        assert!(
            ajoute.ends_with('\n'),
            "newline final conservé : {ajoute:?}"
        );
        assert!(
            ajoute.contains("include \"accounts.beancount\""),
            "autres includes intacts : {ajoute}"
        );

        assert!(
            ensure_transactions_include(&ajoute, 2027, 1).is_none(),
            "pas de doublon pour une année déjà incluse"
        );
        assert!(
            ensure_transactions_include("include \"transactions/*/*.beancount\"\n", 2028, 1)
                .is_none(),
            "un glob toutes années couvre l'année"
        );
        assert!(
            ensure_transactions_include("include \"transactions/2027/01.beancount\"\n", 2027, 1)
                .is_none(),
            "le fichier mensuel exact couvre ce mois"
        );
        assert!(
            ensure_transactions_include("include \"transactions/2027/01.beancount\"\n", 2027, 2)
                .is_some_and(|texte| texte.contains("transactions/2027/02.beancount")),
            "un autre mois inclus explicitement ne couvre pas le mois cible"
        );
    }

    /// Reprise concurrente d'un verrou périmé : un seul processus peut le
    /// retirer, l'autre attend le verrou frais du gagnant (jamais supprimé).
    #[test]
    fn verrou_perime_reprise_unique() {
        // spec: garantir-integrite-ecritures/Verrou d'écriture/Écritures concurrentes
        // spec: garantir-integrite-ecritures/Verrou d'écriture/Reprise concurrente d'un verrou périmé
        let dir = temp_dir("rpa-lock-reprise");
        fs::create_dir_all(&dir).expect("scratch");
        let main = dir.join("main.beancount");
        fs::write(&main, "option \"operating_currency\" \"EUR\"\n").expect("main");
        let lock_path = dir.join(LOCK_FILE);
        fs::write(&lock_path, "0\n").expect("verrou simulé");
        {
            let fichier = File::options()
                .write(true)
                .open(&lock_path)
                .expect("ouverture du verrou");
            let vieux = SystemTime::now() - Duration::from_secs(LOCK_STALE_SECS + 60);
            fichier
                .set_times(fs::FileTimes::new().set_modified(vieux))
                .expect("mtime périmé");
        }

        fn section_critique(
            main: &Path,
            en_section: &std::sync::atomic::AtomicBool,
            entrees: &std::sync::atomic::AtomicUsize,
        ) -> Result<(), CoreError> {
            with_ledger_lock(main, || {
                assert!(
                    !en_section.swap(true, std::sync::atomic::Ordering::SeqCst),
                    "deux écritures en section critique"
                );
                entrees.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                thread::sleep(Duration::from_millis(100));
                en_section.store(false, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })
        }

        let en_section = std::sync::atomic::AtomicBool::new(false);
        let entrees = std::sync::atomic::AtomicUsize::new(0);
        thread::scope(|scope| {
            let a = scope.spawn(|| section_critique(&main, &en_section, &entrees));
            let b = scope.spawn(|| section_critique(&main, &en_section, &entrees));
            assert!(a.join().expect("fil A").is_ok(), "A obtient le verrou");
            assert!(b.join().expect("fil B").is_ok(), "B obtient le verrou");
        });
        assert_eq!(
            entrees.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "les deux écritures ont eu lieu, l'une après l'autre"
        );
        assert!(!lock_path.exists(), "verrou libéré en fin d'écriture");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Le verrou public (`sous_verrou_ecriture`, utilisé par le commit de
    /// l'écran Git) sérialise lui aussi ses sections : jamais deux corps
    /// sous verrou en même temps, et les deux finissent par passer.
    #[test]
    fn sous_verrou_ecriture_serialise_les_sections() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let dir = temp_dir("rpa-lock-public");
        fs::create_dir_all(&dir).expect("scratch");
        let main = dir.join("main.beancount");
        fs::write(&main, "option \"operating_currency\" \"EUR\"\n").expect("main");

        fn section(
            main: &Path,
            en_section: &AtomicBool,
            entrees: &AtomicUsize,
        ) -> Result<u8, CoreError> {
            sous_verrou_ecriture(main, || {
                assert!(
                    !en_section.swap(true, Ordering::SeqCst),
                    "deux sections critiques sous verrou"
                );
                entrees.fetch_add(1, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(50));
                en_section.store(false, Ordering::SeqCst);
                1u8
            })
        }

        let en_section = AtomicBool::new(false);
        let entrees = AtomicUsize::new(0);
        thread::scope(|scope| {
            let a = scope.spawn(|| section(&main, &en_section, &entrees));
            let b = scope.spawn(|| section(&main, &en_section, &entrees));
            assert_eq!(a.join().expect("fil A").expect("A obtient le verrou"), 1);
            assert_eq!(b.join().expect("fil B").expect("B obtient le verrou"), 1);
        });
        assert_eq!(
            entrees.load(Ordering::SeqCst),
            2,
            "les deux sections ont eu lieu, l'une après l'autre"
        );
        assert!(
            !dir.join(LOCK_FILE).exists(),
            "verrou libéré après la dernière section"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// La pré-vérification ne copie ni `.git`, ni les pièces jointes, ni les
    /// liens symboliques (qui feraient récurser sans fin vers un ancêtre).
    #[test]
    fn precheck_ignore_git_et_liens_symboliques() {
        // spec: garantir-integrite-ecritures/Pré-vérification sur copie scratch/Répertoire du ledger volumineux
        let dir = temp_dir("rpa-copy-tree");
        fs::create_dir_all(dir.join(".git/objects")).expect("faux .git");
        fs::write(dir.join(".git/objects/blob"), vec![b'x'; 2048]).expect("objet git");
        fs::write(dir.join("main.beancount"), "option \"title\" \"x\"\n").expect("main");
        fs::write(dir.join("budgets.beancount"), "# budgets\n").expect("include");
        fs::write(dir.join("importers.toml"), "[profil]\n").expect("config");
        fs::write(dir.join("piece.pdf"), vec![b'p'; 4096]).expect("pièce jointe");
        fs::write(dir.join("photo.jpg"), vec![b'j'; 4096]).expect("photo");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&dir, dir.join("boucle")).expect("lien vers l'ancêtre");
            std::os::unix::fs::symlink(dir.join("main.beancount"), dir.join("lien.beancount"))
                .expect("lien vers un fichier");
        }

        let dst = temp_dir("rpa-copy-tree-dst");
        copy_tree(&dir, &dst).expect("copie scratch");

        assert!(dst.join("main.beancount").exists(), "sources copiées");
        assert!(dst.join("budgets.beancount").exists(), "includes copiés");
        assert!(dst.join("importers.toml").exists(), "configuration copiée");
        assert!(!dst.join(".git").exists(), ".git ignoré");
        assert!(!dst.join("piece.pdf").exists(), "pièce jointe ignorée");
        assert!(!dst.join("photo.jpg").exists(), "photo ignorée");
        #[cfg(unix)]
        {
            assert!(
                !dst.join("boucle").exists(),
                "lien vers un répertoire ignoré"
            );
            assert!(
                !dst.join("lien.beancount").exists(),
                "lien symbolique ignoré"
            );
        }

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&dst);
    }

    /// Verifie que le garde Drop nettoie le fichier .write.lock meme
    /// en cas de panic dans la section critique.
    #[test]
    fn verrou_nettoye_apres_panic() {
        let dir = temp_dir("rpa-lock-test");
        let _ = std::fs::create_dir_all(&dir);
        let main = dir.join("main.beancount");
        let lock_path = dir.join(LOCK_FILE);

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            with_ledger_lock(&main, || -> Result<(), CoreError> {
                panic!("panique dans la section critique");
            })
        }));
        assert!(result.is_err(), "le panic doit se propager");
        assert!(
            !lock_path.exists(),
            "le verrou doit etre nettoye apres panic : {}",
            lock_path.display()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
