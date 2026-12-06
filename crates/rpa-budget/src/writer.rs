//! Écriture chirurgicale de `budgets/AAAA.beancount` (au-dessus du writer de
//! `rpa-core`, qui fournit verrou / pré-vérification scratch /
//! atomicité / revalidation).
//!
//! Conventions :
//! - une directive = **une ligne** ; une mise à jour de cellule remplace
//!   exactement cette ligne (span source), les commentaires et l'alignement
//!   du reste du fichier sont préservés ;
//! - une directive nouvelle est insérée à sa place (date, compte) ;
//! - une nouvelle année : création de `budgets/AAAA.beancount` **et** ajout
//!   du `include` dans `main.beancount` en **une seule mutation** (les deux
//!   fichiers sont pré-vérifiés ensemble) ;
//! - `main.beancount` n'est par ailleurs jamais réécrit : les transactions
//!   sont en globs (Q7) mais les budgets sont inclus explicitement — la
//!   seule édition légitime de `main` est l'ajout d'un include d'année.

use std::path::Path;

use rust_decimal::Decimal;
use rustledger_budget::Interval;
use rustledger_core::{Amount, Directive, MetaValue, NaiveDate};

use rpa_core::CoreError;
use rpa_core::Snapshot;
use rpa_core::writer::{
    canonical_directive_block, edit_ledger_file, edit_ledger_files, insert_sorted,
};

use crate::duplicate::interval_keyword;

/// Chemin du fichier budgétaire d'une année : `…/ledger/budgets/YYYY.beancount`.
#[must_use]
pub fn budget_file(main: &Path, year: i16) -> std::path::PathBuf {
    main.parent()
        .unwrap_or_else(|| Path::new("."))
        .join("budgets")
        .join(format!("{year}.beancount"))
}

/// Met à jour la cellule (date, compte, **devise**) d'une année : la directive
/// `custom "budget"` du 1er est réécrite sur place (même intervalle, nouveau
/// montant) ; si elle n'existe pas, une directive `monthly` est insérée au 1er,
/// dans la devise de la ligne. Une directive datée **après** le 1er (supersession
/// en cours de mois) n'est jamais réécrite : l'édition ne couvre que le début du
/// mois. Quand aucune directive ne porte le 1er et que le montant vaut déjà
/// celui de la directive en vigueur, le fichier reste identique à l'octet.
pub fn set_cell(
    snapshot: &Snapshot,
    year: i16,
    date: NaiveDate,
    account: &str,
    currency: &str,
    amount: Decimal,
) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();

    // Localise la directive existante (date + compte + devise).
    let found: Option<usize> = snapshot
        .entries()
        .iter()
        .position(|entry| {
            matches!(&entry.value, Directive::Custom(custom)
                if custom.custom_type == "budget"
                    && custom.date == date
                    && matches!(custom.values.first(), Some(MetaValue::Account(name)) if name.as_str() == account)
                    && devise(custom) == Some(currency))
        });

    if let Some(index) = found {
        // Édition ultra-chirurgicale : seul le token montant de la ligne est
        // remplacé — l'alignement et les octets du reste du fichier (et de la
        // ligne elle-même) sont préservés à l'identique.
        let (_file_id, span) = snapshot.span_of(index)?;
        let source = snapshot.source_of(index)?;
        edit_ledger_file(&main, source.file, move |old| {
            let (start, body, after) = rpa_core::writer::split_directive_block(old, span);
            let new_line = replace_amount_in_line(body, amount).ok_or_else(|| {
                CoreError::Writer(format!(
                    "ligne budget non reconnue, édition refusée : {body:?}"
                ))
            })?;
            Ok(Some(format!("{}{new_line}{after}", &old[..start])))
        })
    } else {
        // Aucune directive au 1er : la valeur vient d'une directive antérieure
        // (héritage). L'éditeur préremplit le montant brut de cette directive,
        // donc valider sans changement ne doit rien écrire — un test de non-
        // régression vérifie l'identité à l'octet.
        let heritage = snapshot
            .entries()
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                matches!(&entry.value, Directive::Custom(custom)
                    if custom.custom_type == "budget"
                        && custom.date < date
                        && matches!(custom.values.first(), Some(MetaValue::Account(name)) if name.as_str() == account)
                        && devise(custom) == Some(currency))
            })
            .max_by_key(|(_, entry)| match &entry.value {
                Directive::Custom(custom) => custom.date,
                _ => date,
            });
        if let Some((index, entry)) = heritage {
            let identique = match &entry.value {
                Directive::Custom(custom) => custom
                    .values
                    .iter()
                    .any(|value| matches!(value, MetaValue::Amount(a) if a.number == amount)),
                _ => false,
            };
            if identique {
                let source = snapshot.source_of(index)?;
                return edit_ledger_file(&main, source.file, |old| Ok(Some(old.to_string())));
            }
        }

        // Insertion (nouvelle directive `monthly`) dans le fichier de l'année.
        let custom = budget_directive(date, account, "monthly", amount, currency);
        insert_budget_directive(&main, year, custom)
    }
}

/// Devise du montant d'une directive budget.
fn devise(custom: &rustledger_core::Custom) -> Option<&str> {
    custom.values.iter().find_map(|value| match value {
        MetaValue::Amount(amount) => Some(amount.currency.as_str()),
        _ => None,
    })
}

// ------------------------------------------------------- aperçu du diff ---

/// Directive `custom "budget"` telle qu'elle vit dans le ledger, pour l'aperçu
/// du diff avant écriture. La devise en fait partie : deux lignes de même
/// compte et même date restent distinctes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectiveBudget {
    pub date: NaiveDate,
    pub compte: String,
    pub intervalle: String,
    pub montant: Decimal,
    pub devise: String,
}

/// Ce qu'une validation de cellule changerait dans `budgets/AAAA.beancount`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApercuCellule {
    /// La directive du 1er est réécrite sur place (même intervalle, nouveau
    /// montant) : les deux lignes ne diffèrent que par le montant.
    Reecriture { ancienne: String, nouvelle: String },
    /// Aucune directive au 1er : une `monthly` y est créée. `heritage`
    /// rappelle la directive encore en vigueur, qui n'est pas modifiée.
    Creation {
        heritage: Option<String>,
        nouvelle: String,
    },
    /// Rien à écrire : le montant visé est déjà celui de la directive en
    /// vigueur (le fichier reste identique à l'octet).
    Inchange,
}

impl ApercuCellule {
    /// Titre court de la confirmation.
    #[must_use]
    pub fn resume(&self) -> &'static str {
        match self {
            Self::Reecriture { .. } => "Réécrire la directive du 1er",
            Self::Creation { .. } => "Créer une directive au 1er",
            Self::Inchange => "Aucune modification",
        }
    }

    /// Lignes du diff : directive actuelle (`-`) puis directive écrite (`+`).
    /// `Inchange` n'a rien à montrer.
    #[must_use]
    pub fn lignes(&self) -> Vec<String> {
        match self {
            Self::Reecriture { ancienne, nouvelle } => {
                vec![format!("- {ancienne}"), format!("+ {nouvelle}")]
            }
            Self::Creation { heritage, nouvelle } => {
                let mut lignes = Vec::with_capacity(2);
                if let Some(ancienne) = heritage {
                    // La directive héritée reste valide : elle n'est pas
                    // remplacée, seule la création s'ajoute.
                    lignes.push(format!("  {ancienne} (inchangée)"));
                }
                lignes.push(format!("+ {nouvelle}"));
                lignes
            }
            Self::Inchange => Vec::new(),
        }
    }
}

/// Ligne `custom "budget"` telle qu'écrite dans le fichier de l'année
/// (intervalle entre guillemets, montant à deux décimales). L'alignement des
/// colonnes du fichier existant peut différer : une réécriture ne remplace que
/// le montant, le reste de la ligne est préservé.
fn ligne_budget(
    date: NaiveDate,
    compte: &str,
    intervalle: &str,
    montant: Decimal,
    devise: &str,
) -> String {
    let rendu = if montant.scale() <= 2 {
        format!("{montant:.2}")
    } else {
        montant.to_string()
    };
    format!("{date} custom \"budget\" {compte} \"{intervalle}\" {rendu} {devise}")
}

/// Aperçu du diff d'une édition de cellule : reproduit la décision de
/// [`set_cell`] — réécriture de la directive du 1er, sinon création d'une
/// `monthly`, sinon rien quand le montant en vigueur est déjà celui saisi —
/// sans rien écrire. La TUI le présente avant d'envoyer la commande.
#[must_use]
pub fn apercu_cellule(
    date: NaiveDate,
    compte: &str,
    devise: &str,
    montant: Decimal,
    directives: &[DirectiveBudget],
) -> ApercuCellule {
    let concernee =
        |d: &&DirectiveBudget| d.compte.as_str() == compte && d.devise.as_str() == devise;

    // Directive du 1er : même décision que `set_cell` (montant seul réécrit).
    if let Some(actuelle) = directives.iter().find(|d| concernee(d) && d.date == date) {
        if actuelle.montant == montant {
            return ApercuCellule::Inchange;
        }
        return ApercuCellule::Reecriture {
            ancienne: ligne_budget(date, compte, &actuelle.intervalle, actuelle.montant, devise),
            nouvelle: ligne_budget(date, compte, &actuelle.intervalle, montant, devise),
        };
    }

    // Pas de directive au 1er : héritage éventuel d'une date antérieure.
    let heritee = directives
        .iter()
        .filter(|d| concernee(d) && d.date < date)
        .max_by_key(|d| d.date);
    match heritee {
        Some(d) if d.montant == montant => ApercuCellule::Inchange,
        Some(d) => ApercuCellule::Creation {
            heritage: Some(ligne_budget(
                d.date,
                compte,
                &d.intervalle,
                d.montant,
                devise,
            )),
            nouvelle: ligne_budget(date, compte, "monthly", montant, devise),
        },
        None => ApercuCellule::Creation {
            heritage: None,
            nouvelle: ligne_budget(date, compte, "monthly", montant, devise),
        },
    }
}

/// Remplace le montant de la directive `custom "budget"` d'un bloc, en
/// préservant tous les autres octets : alignement, **commentaire de fin de
/// ligne** (`; …`) et lignes de continuation indentées (métadonnées). Seule la
/// première ligne du bloc est réécrite ; retourne le bloc avec son `\n` final.
///
/// Montant et devise ferment la première ligne une fois le commentaire écarté :
/// un `; …` en fin de ligne ne peut donc plus être pris pour la devise, ni une
/// métadonnée indentée pour le montant. L'intervalle entre guillemets reste
/// facultatif (formes écrites à la main, sans `"monthly"`).
fn replace_amount_in_line(block: &str, new_amount: Decimal) -> Option<String> {
    let (premiere, reste) = block.split_once('\n').unwrap_or((block, ""));

    // Tokens de la première ligne : runs non blancs, guillemets compris ; un
    // `;` hors guillemets ouvre un commentaire, qui n'est pas tokenisé.
    let mut tokens: Vec<(usize, usize)> = Vec::new();
    let mut start: Option<usize> = None;
    let mut guillemets = false;
    for (index, ch) in premiere.char_indices() {
        if ch == '"' {
            guillemets = !guillemets;
            start.get_or_insert(index);
        } else if !guillemets && ch == ';' {
            if let Some(s) = start.take() {
                tokens.push((s, index));
            }
            break;
        } else if !guillemets && ch.is_whitespace() {
            if let Some(s) = start.take() {
                tokens.push((s, index));
            }
        } else {
            start.get_or_insert(index);
        }
    }
    if let Some(s) = start {
        tokens.push((s, premiere.len()));
    }

    let token = |i: usize| tokens.get(i).map(|&(s, e)| &premiere[s..e]);
    let marque = tokens
        .iter()
        .position(|&(s, e)| &premiere[s..e] == "\"budget\"")?;
    if marque == 0 || token(marque - 1) != Some("custom") || tokens.len() < marque + 3 {
        return None;
    }
    // Montant et devise ferment la ligne (commentaire exclu) : l'intervalle
    // entre guillemets est facultatif dans une directive écrite à la main.
    let number_token = tokens.get(tokens.len() - 2)?;
    let currency_token = tokens.last()?;
    premiere[number_token.0..number_token.1]
        .parse::<Decimal>()
        .ok()?;
    let devise = &premiere[currency_token.0..currency_token.1];
    let mut chars = devise.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_uppercase())
        || !chars.all(|c| {
            c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '\'' | '.' | '_' | '-')
        })
    {
        return None;
    }

    let mut out = String::with_capacity(block.len() + 8);
    out.push_str(&premiere[..number_token.0]);
    // Échelle monétaire canonique : `0` s'écrit `0.00`, comme le formateur.
    let rendu = if new_amount.scale() <= 2 {
        format!("{new_amount:.2}")
    } else {
        new_amount.to_string()
    };
    out.push_str(&rendu);
    out.push_str(&premiere[number_token.1..]);
    out.push('\n');
    out.push_str(reste);
    Some(out)
}

/// Écrit le commentaire d'une ligne de grille (compte) dans le fichier
/// budget de l'année : une ligne `; note` **immédiatement au-dessus** de la
/// première directive `custom "budget"` du compte (cf. [`crate::commentaires`]
/// pour la convention de lecture). Un commentaire vide (après nettoyage)
/// supprime le bloc existant ; le reste du fichier est préservé à l'octet.
/// Refuse si le compte n'a aucune directive dans le fichier de l'année.
///
/// Le snapshot doit être **à jour du fichier** : les spans qu'il porte sont
/// des offsets d'octets, toute écriture simultanée depuis un snapshot plus
/// ancien corromprait le patch — rechargez le snapshot après chaque
/// écriture (c'est ce que fait le worker GUI à chaque commande).
pub fn set_comment(
    snapshot: &Snapshot,
    year: i16,
    account: &str,
    comment: &str,
) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();
    let note = crate::commentaires::nettoie(comment);

    // Première directive budget du compte dans l'année : c'est à elle que la
    // ligne de grille correspond, et c'est là que le commentaire s'attache.
    let found = snapshot
        .entries()
        .iter()
        .position(|entry| {
            matches!(&entry.value, Directive::Custom(custom)
                if custom.custom_type == "budget"
                    && custom.date.year() == year
                    && matches!(custom.values.first(), Some(MetaValue::Account(name)) if name.as_str() == account))
        })
        .ok_or_else(|| {
            CoreError::Writer(format!(
                "aucune directive budget de {account} en {year} : commentaire refusé"
            ))
        })?;

    let (_file_id, span) = snapshot.span_of(found)?;
    let source = snapshot.source_of(found)?;
    // La directive visée doit vivre dans le fichier de l'année demandée
    // (comparaison canonique : la copie scratch a des chemins absolus, le
    // résolu aussi).
    let attendu = budget_file(&main, year);
    let meme_fichier = match (
        std::fs::canonicalize(&source.file),
        std::fs::canonicalize(&attendu),
    ) {
        (Ok(a), Ok(b)) => a == b,
        _ => source.file == attendu,
    };
    if !meme_fichier {
        return Err(CoreError::Writer(format!(
            "directive budget de {account} en {year} hors du fichier de l'année ({})",
            source.file.display()
        )));
    }

    edit_ledger_file(&main, source.file, move |old| {
        let (start, _body, _after) = rpa_core::writer::split_directive_block(old, span);
        // Bloc de lignes `;` contiguës immédiatement au-dessus de la
        // directive : un blanc ou un `#` casse le rattachement (même
        // convention que la lecture).
        let mut bloc_debut = start;
        let mut cursor = start;
        while cursor > 0 {
            let nl = old[..cursor - 1].rfind('\n').map_or(0, |i| i + 1);
            let ligne = old[nl..cursor - 1].trim_end();
            if ligne.trim_start().starts_with(';') {
                bloc_debut = nl;
                cursor = nl;
            } else {
                break;
            }
        }
        let bloc_actuel = &old[bloc_debut..start];
        if note.is_empty() {
            if bloc_actuel.is_empty() {
                // Supprimer un commentaire absent : no-op (la revalidation
                // du writer reste utile, on ne court-circuite pas).
                return Ok(Some(old.to_string()));
            }
            return Ok(Some(format!("{}{}", &old[..bloc_debut], &old[start..])));
        }
        let bloc = format!("; {note}\n");
        if bloc_actuel == bloc {
            return Ok(Some(old.to_string()));
        }
        Ok(Some(format!(
            "{}{}{}",
            &old[..bloc_debut],
            bloc,
            &old[start..]
        )))
    })
}

/// Génère le fichier d'une année complète (duplication) : crée
/// `budgets/YYYY.beancount` avec les directives fournies **et** l'include
/// dans `main.beancount`, en une mutation unique. Refuse d'écraser un
/// fichier existant (les éditions manuelles seraient perdues).
pub fn write_year(
    snapshot: &Snapshot,
    year: i16,
    directives: &[Directive],
) -> Result<Snapshot, CoreError> {
    let main = snapshot.main.clone();
    let target = budget_file(&main, year);
    if target.exists() {
        return Err(CoreError::Writer(format!(
            "refus d'écraser {} : supprimez-le d'abord (ou éditez-le)",
            target.display()
        )));
    }
    if directives.is_empty() {
        return Err(CoreError::Writer(
            "aucune directive de budget à écrire".to_string(),
        ));
    }

    let mut content = String::from(concat!(
        "# Budget annuel — SEULE SOURCE DE VÉRITÉ budgétaire du foyer.\n",
        "# Généré par rpa (duplication d'année) ; une directive = une ligne,\n",
        "# édition chirurgicale par la GUI. `0.00 EUR` = mois sans ce poste.\n"
    ));
    // Format canonique du lot entier (alignement des montants cohérent sur
    // toutes les lignes — même moteur que `rledger format`).
    content.push_str(&rustledger_core::format::format_directives(
        directives.iter(),
        &rustledger_core::format::FormatConfig::default(),
    ));

    let include_line = format!("include \"budgets/{year}.beancount\"");
    let year_for_closure = year;
    let mut changes = vec![rpa_core::writer::FileChange::new(
        target.clone(),
        move |_| Ok(Some(content.clone())),
    )];
    changes.push(rpa_core::writer::FileChange::new(
        main.clone(),
        move |old| Ok(Some(ensure_include(old, year_for_closure, &include_line))),
    ));
    edit_ledger_files(&main, changes)
}

// ------------------------------------------------------------------ helpers ---

/// Directive `custom "budget"` canonique.
#[must_use]
pub fn budget_directive(
    date: NaiveDate,
    account: &str,
    interval: &str,
    amount: Decimal,
    currency: &str,
) -> Directive {
    Directive::Custom(
        rustledger_core::Custom::new(date, "budget")
            .with_value(MetaValue::Account(rustledger_core::Account::from(account)))
            .with_value(MetaValue::String(interval.to_string()))
            .with_value(MetaValue::Amount(Amount::new(
                amount,
                rustledger_core::Currency::from(currency),
            ))),
    )
}

/// Insère une directive budget (création du fichier de l'année + include si
/// nécessaire).
fn insert_budget_directive(
    main: &Path,
    year: i16,
    directive: Directive,
) -> Result<Snapshot, CoreError> {
    let target = budget_file(main, year);
    let block = canonical_directive_block(&directive);
    let iso = directive_date_iso(&directive).unwrap_or_default();

    if target.exists() {
        edit_ledger_file(main, target, move |old| {
            Ok(Some(insert_sorted(old, &block, &iso, None)))
        })
    } else {
        let header = format!(
            concat!(
                "# Budget {year} — SEULE SOURCE DE VÉRITÉ budgétaire du foyer.\n",
                "# Une directive = une ligne, édition chirurgicale par la GUI.\n"
            ),
            year = year
        );
        let content = insert_sorted("", &block, &iso, Some(&header));
        let include_line = format!("include \"budgets/{year}.beancount\"");
        let mut changes = vec![rpa_core::writer::FileChange::new(target, move |_| {
            Ok(Some(content.clone()))
        })];
        let year_closure = year;
        changes.push(rpa_core::writer::FileChange::new(
            main.to_path_buf(),
            move |old| Ok(Some(ensure_include(old, year_closure, &include_line))),
        ));
        edit_ledger_files(main, changes)
    }
}

/// Date ISO d'une directive budget (pour l'insertion triée).
fn directive_date_iso(directive: &Directive) -> Option<String> {
    match directive {
        Directive::Custom(custom) => Some(custom.date.to_string()),
        _ => None,
    }
}

/// Garantit la présence de `include "budgets/YYYY.beancount"` dans `main` :
/// inséré **trié par année croissante** (après le dernier include de budget
/// d'année inférieure, avant le premier d'année supérieure), sinon après
/// `include "accounts.beancount"`, sinon après le dernier include.
fn ensure_include(old: &str, year: i16, include_line: &str) -> String {
    // Reconnu à l'identique, avec un commentaire de fin de ligne, ou couvert
    // par le glob `budgets/*.beancount` : un include en double ferait échouer
    // le chargement (`Duplicate filename parsed`).
    if old.lines().any(|line| couvre_annee(line, year)) {
        return old.to_string();
    }

    let lines: Vec<&str> = old.lines().collect();

    let is_budget_include =
        |line: &str| include_path(line).is_some_and(|path| path.starts_with("budgets/"));
    let is_accounts = |line: &str| include_path(line) == Some("accounts.beancount");
    let is_include = |line: &str| include_path(line).is_some();

    // Position d'insertion pour maintenir les includes de budget triés
    // par année croissante.
    let position = lines
        .iter()
        .enumerate()
        .find(|(_, line)| is_budget_include(line) && budget_year(line).is_some_and(|y| y > year))
        .map(|(index, _)| index) // insérer juste avant le premier budget > year
        .or_else(|| {
            // Aucune année supérieure : insérer après le dernier include de budget
            lines
                .iter()
                .enumerate()
                .rfind(|(_, line)| is_budget_include(line))
                .map(|(index, _)| index + 1)
        })
        .or_else(|| {
            // Pas d'include de budget : après include "accounts.beancount"
            lines
                .iter()
                .position(|&line| is_accounts(line))
                .map(|i| i + 1)
        })
        .or_else(|| {
            // Sinon : après le dernier include
            lines
                .iter()
                .enumerate()
                .rfind(|(_, line)| is_include(line))
                .map(|(i, _)| i + 1)
        })
        .unwrap_or(lines.len());

    let mut out = String::with_capacity(old.len() + include_line.len() + 2);
    for (index, line) in lines.iter().enumerate() {
        out.push_str(line);
        out.push('\n');
        if index + 1 == position {
            out.push_str(include_line);
            out.push('\n');
        }
    }
    if position >= lines.len() {
        out.push_str(include_line);
        out.push('\n');
    }
    out
}

/// Chemin cité d'une ligne `include "…"` : espaces multiples et commentaire
/// de fin de ligne (`; …`, `# …`) tolérés.
fn include_path(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("include")?;
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let rest = rest.trim_start().strip_prefix('"')?;
    let fin = rest.find('"')?;
    Some(&rest[..fin])
}

/// Cette ligne d'include couvre-t-elle l'année : fichier de l'année ou glob
/// `budgets/*.beancount` ?
fn couvre_annee(line: &str, year: i16) -> bool {
    let Some(path) = include_path(line) else {
        return false;
    };
    path == format!("budgets/{year}.beancount") || path == "budgets/*.beancount"
}

/// Année d'une ligne `include "budgets/YYYY.beancount"`.
fn budget_year(line: &str) -> Option<i16> {
    include_path(line)?
        .strip_prefix("budgets/")?
        .strip_suffix(".beancount")?
        .parse()
        .ok()
}

/// Mot-clé d'intervalle (ré-export pratique depuis [`crate::duplicate`]).
#[must_use]
pub fn interval_of(interval: Interval) -> &'static str {
    interval_keyword(interval)
}
