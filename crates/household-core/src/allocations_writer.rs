//! Writer pour le fichier `allocations_epargnes.beancount`.
//!
//! Fournit l'ajout/mise à jour et la suppression physique d'enveloppes d'allocation,
//! suivant le même schéma transactionnel que les autres writers :
//! - copie scratch + pré-validation rustledger
//! - écriture atomique (temporaire + rename)
//! - verrou `.write.lock`
//! - réécriture triée par (date, nom)

use std::path::{Path, PathBuf};

use rust_decimal::Decimal;
use rustledger_core::{Amount, Currency, Custom, Directive, MetaValue, NaiveDate};

use crate::error::CoreError;
use crate::snapshot::Snapshot;
use crate::writer::{FileChange, canonical_directive_block, edit_ledger_file, edit_ledger_files};

/// Nom du fichier d'allocations (à la racine du ledger, même niveau que main.beancount).
pub const ALLOCATIONS_FILE: &str = "allocations_epargnes.beancount";

/// Chemin du fichier d'allocations résolu depuis le main.beancount.
#[must_use]
pub fn allocations_file(main: &Path) -> PathBuf {
    main.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(ALLOCATIONS_FILE)
}

/// Ajoute ou met à jour une allocation (enveloppe) dans `allocations_epargnes.beancount`.
///
/// Une ligne `custom "allocation" "Nom" MONTANT EUR` datée de `date` est ajoutée.
/// Si une enveloppe du même nom existe déjà, l'ancienne ligne reste dans l'historique
/// (la lecture ne garde que la dernière valeur datée).
pub fn write_allocation(
    snapshot: &Snapshot,
    date: NaiveDate,
    nom: &str,
    montant: Decimal,
) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();
    let target = allocations_file(&main);

    let directive = allocation_directive(date, nom, montant);
    let block = canonical_directive_block(&directive);
    let iso = date.to_string();

    // En-tête si fichier neuf
    let header = if !target.exists() {
        Some(
            "# Allocations d'épargne — une ligne = une enveloppe.\n# Dernière valeur datée par nom fait foi. Format: DATE custom \"allocation\" \"NOM\" MONTANT DEVISE\n",
        )
    } else {
        None
    };

    let mut changes = vec![FileChange::new(target, move |old| {
        Ok(Some(crate::writer::insert_sorted(
            old, &block, &iso, header,
        )))
    })];

    // Un ledger qui n'inclut pas le fichier verrait l'écriture sans effet :
    // l'include est ajouté dans la même mutation atomique (même règle que
    // l'include d'une année de budget).
    if !main_inclut_allocations(&main) {
        changes.push(FileChange::new(main.clone(), |old| {
            Ok(Some(ensure_include(old)))
        }));
    }

    edit_ledger_files(&main, changes)
}

/// Chemin cible d'une ligne `include "…"` : espaces multiples, indentation et
/// commentaire de fin de ligne tolérés.
fn include_cible(line: &str) -> Option<&str> {
    let reste = line.trim().strip_prefix("include")?.trim_start();
    let reste = reste.strip_prefix('"')?;
    let fin = reste.find('"')?;
    Some(&reste[..fin])
}

/// Vrai si `chemin` désigne le fichier d'allocations (même nom, éventuellement
/// précédé d'un répertoire relatif).
fn cible_allocations(chemin: &str) -> bool {
    chemin == ALLOCATIONS_FILE || chemin.ends_with(&format!("/{ALLOCATIONS_FILE}"))
}

/// Vrai si `main.beancount` inclut le fichier d'allocations, quel que soit le
/// formatage de la ligne (`include  "…"  ; commentaire`).
fn main_inclut_allocations(main: &Path) -> bool {
    std::fs::read_to_string(main)
        .map(|texte| {
            texte
                .lines()
                .any(|l| include_cible(l).is_some_and(cible_allocations))
        })
        .unwrap_or(false)
}

/// Garantit `include "allocations_epargnes.beancount"` dans `main.beancount` :
/// inséré après le dernier `include` existant (ordre stable et déterministe),
/// sinon en fin de fichier. Contenu inchangé si l'include est déjà là, même
/// écrit avec un autre espacement ou un commentaire de fin de ligne (un
/// doublon ferait échouer le chargement : `Duplicate filename parsed`).
fn ensure_include(old: &str) -> String {
    if old
        .lines()
        .any(|l| include_cible(l).is_some_and(cible_allocations))
    {
        return old.to_string();
    }
    let include_line = format!("include \"{ALLOCATIONS_FILE}\"");
    let mut lignes: Vec<String> = old.lines().map(String::from).collect();
    let position = lignes
        .iter()
        .rposition(|l| l.trim_start().starts_with("include"))
        .map_or(lignes.len(), |i| i + 1);
    lignes.insert(position, include_line);
    let mut out = lignes.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Nom d'enveloppe d'une ligne `DATE custom "allocation" "NOM" …`.
fn nom_allocation(line: &str) -> Option<&str> {
    const PREFIXE: &str = "custom \"allocation\" \"";
    let trimmed = line.trim();
    let octets = trimmed.as_bytes();
    // Une directive commence par une date ISO (chiffres et tirets).
    if octets.len() < 10
        || !octets[..10]
            .iter()
            .all(|b| b.is_ascii_digit() || *b == b'-')
    {
        return None;
    }
    let debut = trimmed.find(PREFIXE)? + PREFIXE.len();
    let fin = trimmed[debut..].find('"')? + debut;
    Some(&trimmed[debut..fin])
}

/// Supprime physiquement une enveloppe d'allocation de `allocations_epargnes.beancount`.
///
/// Réécrit le fichier complet : toutes les lignes de l'enveloppe supprimée sont
/// retirées, les autres enveloppes ne conservent que leur **dernière** ligne
/// (l'historique n'a plus d'intérêt une fois l'enveloppe retirée). Le tri
/// (date, nom) est préservé.
pub fn remove_allocation(snapshot: &Snapshot, nom: &str) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();
    let target = allocations_file(&main);

    if !target.exists() {
        return Err(CoreError::Writer(format!(
            "fichier allocations introuvable : {}",
            target.display()
        )));
    }

    edit_ledger_file(&main, target.clone(), move |old| {
        let lignes: Vec<&str> = old.lines().collect();
        let noms: Vec<Option<&str>> = lignes.iter().map(|l| nom_allocation(l)).collect();

        // Dernière occurrence de chaque enveloppe : elle seule est conservée.
        let mut derniere: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for (idx, nom_ligne) in noms.iter().enumerate() {
            if let Some(nom_ligne) = nom_ligne {
                derniere.insert(nom_ligne, idx);
            }
        }

        let mut retire = false;
        let mut gardees: Vec<&str> = Vec::with_capacity(lignes.len());
        for (idx, ligne) in lignes.iter().enumerate() {
            match noms[idx] {
                Some(nom_ligne) if nom_ligne == nom => retire = true,
                Some(nom_ligne) if derniere.get(nom_ligne) != Some(&idx) => retire = true,
                _ => gardees.push(ligne),
            }
        }

        if !retire {
            return Ok(None); // Rien à faire
        }

        Ok(Some(normalise(gardees.join("\n"))))
    })
}

/// Génère une directive `custom "allocation"` canonique.
fn allocation_directive(date: NaiveDate, nom: &str, montant: Decimal) -> Directive {
    Directive::Custom(
        Custom::new(date, "allocation")
            .with_value(MetaValue::String(nom.to_string()))
            .with_value(MetaValue::Amount(Amount::new(
                montant,
                Currency::from("EUR"),
            ))),
    )
}

/// Contenu canonique après retrait de lignes : une seule ligne vide entre
/// directives, un seul `\n` final. L'écriture, elle, n'a plus besoin de cette
/// compensation : `insert_sorted` produit déjà cet espacement.
fn normalise(texte: String) -> String {
    let mut out = normalize_blank_lines(texte);
    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Normalise les séquences de 3+ lignes vides en une seule ligne vide.
fn normalize_blank_lines(text: String) -> String {
    let mut out = text;
    while out.contains("\n\n\n") {
        out = out.replace("\n\n\n", "\n\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::allocations::parse_allocations;
    use rust_decimal_macros::dec;
    use std::path::PathBuf;

    /// Ledger scratch dont le `main.beancount` est fourni tel quel.
    fn scratch_brut(main_texte: &str, contenu: Option<&str>) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "household-alloc-writer-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("scratch writer");
        let main = dir.join("main.beancount");
        std::fs::write(&main, main_texte).expect("écriture main.beancount");
        if let Some(contenu) = contenu {
            std::fs::write(dir.join(ALLOCATIONS_FILE), contenu).expect("écriture allocations");
        }
        main
    }

    /// Ledger scratch : `main.beancount` (avec ou sans include) et, si `contenu`
    /// est fourni, le fichier d'allocations à côté.
    fn scratch_ledger(avec_include: bool, contenu: Option<&str>) -> PathBuf {
        let entete = if avec_include {
            "include \"allocations_epargnes.beancount\"\n"
        } else {
            "option \"operating_currency\" \"EUR\"\n"
        };
        scratch_brut(entete, contenu)
    }

    fn nettoyer(main: &Path) {
        if let Some(dir) = main.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn write_allocation_cree_le_fichier() {
        // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Nouvelle enveloppe
        // spec: garantir-integrite-ecritures/Writer pour allocations_epargnes.beancount/Ajout ou mise à jour d'une allocation
        let main = scratch_ledger(false, None);
        let snapshot = Snapshot::load(&main).expect("chargement du ledger scratch");
        let date = NaiveDate::new(2026, 11, 22).expect("date");

        write_allocation(&snapshot, date, "Voiture", dec!(15000)).expect("écriture");

        let texte = std::fs::read_to_string(allocations_file(&main)).expect("fichier créé");
        assert!(
            texte.contains("custom \"allocation\" \"Voiture\""),
            "{texte}"
        );
        assert!(texte.contains("15000"), "{texte}");
        assert!(
            texte.starts_with("# Allocations d'épargne"),
            "en-tête : {texte}"
        );
        // Fichier canonique : un seul \n final, pas de lignes vides résiduelles.
        assert!(texte.ends_with("EUR\n"), "fin de fichier : {texte:?}");
        assert!(
            !texte.contains("\n\n\n"),
            "lignes vides en excès : {texte:?}"
        );
        nettoyer(&main);
    }

    #[test]
    fn write_allocation_refuse_quand_le_verrou_est_tenu() {
        // spec: garantir-integrite-ecritures/Writer pour allocations_epargnes.beancount/Verrou concurrent
        let main = scratch_ledger(
            true,
            Some("2026-11-01 custom \"allocation\" \"Auto\" 1200 EUR\n"),
        );
        let snapshot = Snapshot::load(&main).expect("chargement");
        let verrou = main.parent().expect("parent").join(".write.lock");
        std::fs::write(&verrou, "autre-processus\n").expect("verrou simulé");

        let date = NaiveDate::new(2026, 11, 22).expect("date");
        let resultat = write_allocation(&snapshot, date, "Voiture", dec!(15000));

        let Err(erreur) = resultat else {
            panic!("écriture acceptée alors que le verrou est tenu");
        };
        assert!(
            erreur.to_string().contains("verrouillé"),
            "erreur explicite : {erreur}"
        );
        let texte = std::fs::read_to_string(allocations_file(&main)).expect("fichier");
        assert!(!texte.contains("Voiture"), "fichier inchangé : {texte}");

        std::fs::remove_file(&verrou).ok();
        nettoyer(&main);
    }

    #[test]
    fn write_allocation_refuse_si_le_ledger_est_invalide() {
        // spec: garantir-integrite-ecritures/Writer pour allocations_epargnes.beancount/Échec de pré-validation
        let main = scratch_ledger(
            true,
            Some("2026-11-01 custom \"allocation\" \"Auto\" 1200 EUR\n"),
        );
        let snapshot = Snapshot::load(&main).expect("chargement");
        let avant = std::fs::read_to_string(allocations_file(&main)).expect("fichier");

        // Le ledger est corrompu APRÈS le chargement : la pré-validation doit refuser.
        std::fs::write(
            &main,
            "include \"allocations_epargnes.beancount\"\ndate invalide !!!\n",
        )
        .expect("corruption volontaire");

        let date = NaiveDate::new(2026, 11, 22).expect("date");
        let resultat = write_allocation(&snapshot, date, "Voiture", dec!(15000));

        assert!(resultat.is_err(), "écriture refusée : {resultat:?}");
        let apres = std::fs::read_to_string(allocations_file(&main)).expect("fichier");
        assert_eq!(avant, apres, "le fichier original reste inchangé");
        nettoyer(&main);
    }

    #[test]
    fn write_allocation_ajoute_l_include_manquant() {
        // spec: garantir-integrite-ecritures/Writer pour allocations_epargnes.beancount/Include ajouté à la première écriture
        // Un ledger sans include verrait l'écriture sans effet : l'include est
        // ajouté par la même mutation, sinon l'enveloppe reste invisible.
        let main = scratch_ledger(false, None);
        let snapshot = Snapshot::load(&main).expect("chargement du ledger scratch");
        assert!(!main_inclut_allocations(&main), "pas d'include au départ");
        let date = NaiveDate::new(2026, 11, 22).expect("date");

        let apres = write_allocation(&snapshot, date, "Vacances", dec!(2400)).expect("écriture");

        let main_texte = std::fs::read_to_string(&main).expect("main.beancount");
        assert!(
            main_texte.contains("include \"allocations_epargnes.beancount\""),
            "include ajouté : {main_texte}"
        );
        assert!(apres.is_valid(), "ledger valide après ajout de l'include");
        assert_eq!(
            parse_allocations(&apres).get("Vacances"),
            Some(&dec!(2400)),
            "l'enveloppe est visible dans le snapshot rechargé"
        );

        // Deuxième écriture : l'include est déjà là, il n'est pas dupliqué.
        let date2 = NaiveDate::new(2026, 11, 23).expect("date");
        write_allocation(&apres, date2, "Auto", dec!(1200)).expect("2e écriture");
        let main_texte = std::fs::read_to_string(&main).expect("main.beancount");
        assert_eq!(
            main_texte
                .matches("include \"allocations_epargnes.beancount\"")
                .count(),
            1,
            "include non dupliqué : {main_texte}"
        );
        nettoyer(&main);
    }

    #[test]
    fn write_allocation_historise_et_accepte_zero() {
        // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Montant à zéro (suppression logique)
        let main = scratch_ledger(true, Some(""));
        let snapshot = Snapshot::load(&main).expect("chargement du ledger scratch");
        let date = NaiveDate::new(2026, 11, 22).expect("date");

        let apres = write_allocation(&snapshot, date, "EtudesEnfants", dec!(2400)).expect("1re");
        assert_eq!(
            parse_allocations(&apres).get("EtudesEnfants"),
            Some(&dec!(2400))
        );
        let apres = write_allocation(&apres, date, "EtudesEnfants", dec!(0)).expect("2e");

        // Les deux lignes restent (historique) ; la dernière valeur datée fait foi.
        let texte = std::fs::read_to_string(allocations_file(&main)).expect("fichier");
        assert_eq!(texte.matches("EtudesEnfants").count(), 2, "{texte}");
        assert!(!texte.contains("\n\n\n"), "{texte:?}");
        assert_eq!(
            parse_allocations(&apres).get("EtudesEnfants"),
            Some(&dec!(0))
        );
        nettoyer(&main);
    }

    #[test]
    fn include_allocation_formate_differemment_n_est_pas_duplique() {
        // spec: garantir-integrite-ecritures/Writer pour allocations_epargnes.beancount/Include déjà présent sous un autre formatage
        // Un include à espaces multiples et commentaire de fin de ligne ne doit
        // pas être reconnu à l'octet près : un doublon fait échouer le
        // chargement (`Duplicate filename parsed`) et l'écriture est refusée.
        let main = scratch_brut(
            "option \"operating_currency\" \"EUR\"\ninclude  \"allocations_epargnes.beancount\"  ; allocations\n",
            Some("2026-11-01 custom \"allocation\" \"Auto\" 1200 EUR\n"),
        );
        let snapshot = Snapshot::load(&main).expect("chargement du ledger scratch");
        let date = NaiveDate::new(2026, 11, 22).expect("date");

        let apres = write_allocation(&snapshot, date, "Voiture", dec!(15000)).expect("écriture");

        let main_texte = std::fs::read_to_string(&main).expect("main.beancount");
        assert_eq!(
            main_texte.matches(ALLOCATIONS_FILE).count(),
            1,
            "include non dupliqué : {main_texte}"
        );
        assert!(
            main_texte.contains("; allocations"),
            "la ligne d'origine reste intacte : {main_texte}"
        );
        assert_eq!(
            parse_allocations(&apres).get("Voiture"),
            Some(&dec!(15000)),
            "l'enveloppe est relue sans erreur de fichier dupliqué"
        );
        assert_eq!(parse_allocations(&apres).get("Auto"), Some(&dec!(1200)));
        nettoyer(&main);
    }

    #[test]
    fn remove_allocation_retire_toutes_les_lignes() {
        // spec: epargne-allocations/Suppression physique d'une enveloppe/Suppression d'une enveloppe
        // spec: garantir-integrite-ecritures/Writer pour allocations_epargnes.beancount/Suppression physique d'une enveloppe
        let main = scratch_ledger(
            true,
            Some(
                "2026-11-01 custom \"allocation\" \"Vacances\" 2400 EUR\n\n\
                 2026-11-02 custom \"allocation\" \"Vacances\" 3000 EUR\n\n\
                 2026-10-01 custom \"allocation\" \"Auto\" 1000 EUR\n\n\
                 2026-11-02 custom \"allocation\" \"Auto\" 1200 EUR\n",
            ),
        );
        let snapshot = Snapshot::load(&main).expect("chargement du ledger scratch");
        assert_eq!(parse_allocations(&snapshot).len(), 2);

        let apres = remove_allocation(&snapshot, "Vacances").expect("suppression");

        let texte = std::fs::read_to_string(allocations_file(&main)).expect("fichier");
        assert!(!texte.contains("Vacances"), "{texte}");
        let restantes = parse_allocations(&apres);
        assert_eq!(restantes.len(), 1, "{restantes:?}");
        assert_eq!(restantes.get("Auto"), Some(&dec!(1200)));
        // Les autres enveloppes ne conservent que leur dernière ligne.
        assert_eq!(texte.matches("Auto").count(), 1, "{texte}");
        assert!(
            !texte.contains("1000"),
            "historique de Auto retiré : {texte}"
        );
        assert!(!texte.contains("\n\n\n"), "{texte:?}");
        nettoyer(&main);
    }

    #[test]
    fn allocation_directive_format() {
        let date = NaiveDate::new(2026, 11, 22).expect("valid date");
        let directive = allocation_directive(date, "Vacances", dec!(2400));
        let block = canonical_directive_block(&directive);
        assert!(block.contains("custom \"allocation\""));
        assert!(block.contains("Vacances"));
        assert!(block.contains("2400"));
        assert!(block.contains("EUR"));
    }
}
