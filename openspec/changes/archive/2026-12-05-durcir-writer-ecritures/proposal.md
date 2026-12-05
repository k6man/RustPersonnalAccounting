# Proposal

## Why

Six défauts du chemin d'écriture commun (`household-core::writer`, `allocations_writer`) peuvent
produire un ledger faux ou refuser une écriture légitime :

1. **Deux patches sur la même cible** : `edit_ledger_files` applique chaque patch au contenu
   **disque**, sans fusion. `replace_transaction` qui change d'année envoie `main.beancount` deux
   fois (retrait de l'ancienne transaction + ajout de l'include) ; le second patch écrase le
   premier. Quand l'ancienne transaction est écrite dans `main.beancount`, elle **reste** et la
   nouvelle est ajoutée : doublon silencieux accepté par la pré-vérification.
2. **Chemin relatif** : `canonize` rend le chemin tel quel quand aucun ancêtre n'est
   canonisable, et la pré-vérification exige un préfixe absolu. Un ledger neuf ouvert par
   `compta-foyer main.beancount` ne peut pas créer `transactions/AAAA/` : première écriture
   refusée « cible hors ledger ».
3. **Espacement** : le formateur rustledger termine chaque directive par `\n` et l'insertion
   ajoute `\n\n`, d'où deux lignes vides entre les blocs et un fichier terminé par `\n\n\n` —
   diffs git sales, style différent du ledger tenu à la main.
4. **Include d'allocations reconnu à l'octet près** : un include écrit avec des espaces
   multiples ou un commentaire de fin de ligne n'est pas reconnu et est **dupliqué** ; le loader
   rustledger traite le doublon comme une erreur fatale (`Duplicate filename parsed`), donc
   l'écriture est refusée. Par ailleurs `remove_allocation` documente ne conserver que la
   dernière ligne des autres enveloppes alors que le code garde tout l'historique : la promesse
   du requirement « Suppression physique d'une enveloppe » n'est pas tenue.
5. **Copie scratch non bornée** : la pré-vérification copie tout le répertoire du ledger à
   chaque écriture, `.git` inclus (le vrai ledger est un dépôt séparé, ADR-004), et suit les
   liens symboliques (récursion non bornée sur un lien vers un ancêtre).
6. **Reprise de verrou non sûre** : deux processus qui attendent le même verrou périmé peuvent
   le supprimer tous les deux ; le second peut supprimer le verrou **frais** du premier, qui
   entre alors en section critique sans exclusion.

## What Changes

- `edit_ledger_files` garantit **un seul patch par cible** : les patches d'une même cible sont
  fusionnés avant la pré-vérification (ou la mutation est refusée explicitement), jamais
  écrasés dans l'ordre du vecteur.
- La résolution des cibles accepte un `main.beancount` désigné par un chemin relatif : la racine
  du ledger est canonisée une fois et les cibles sont comparées dans le même référentiel.
- L'insertion produit un espacement canonique (une ligne vide entre blocs, un seul saut final),
  idempotent sur les écritures successives ; les writers spécialisés n'ont plus à compenser.
- L'include de `allocations_epargnes.beancount` est reconnu quel que soit son formatage (espaces
  multiples, commentaire de fin de ligne) et n'est jamais dupliqué ; `remove_allocation` aligne
  son comportement sur sa documentation (dernière ligne de chaque autre enveloppe).
- La copie scratch se limite aux fichiers utiles au chargement du ledger (`.beancount`, `.toml`,
  options), ignore `.git` et les caches, et ne suit pas les liens symboliques.
- La reprise d'un verrou périmé est atomique : un seul processus peut le retirer, et le verrou
  frais d'un autre processus n'est jamais supprimé.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `garantir-integrite-ecritures` : « Écriture canonique et chirurgicale » précise l'espacement
  produit ; « Pré-vérification sur copie scratch » accepte les chemins relatifs et borne la
  copie ; « Atomicité et revalidation » interdit deux patches concurrents sur une cible ;
  « Verrou d'écriture » précise la reprise sûre d'un verrou périmé ; « Writer pour
  allocations_epargnes.beancount » reconnaît l'include quel que soit son formatage et aligne la
  suppression sur la documentation.

## Impact

- **Crates touchées** : `household-core` (`writer::edit_ledger_files`, `canonize`,
  `insert_sorted`, `copy_tree`, `with_ledger_lock`, `allocations_writer`), tests `writer.rs` et
  `allocations_writer.rs`.
- **Format ledger** : contenu sémantiquement identique ; seul l'espacement des blocs insérés est
  normalisé (une ligne vide, un seul `\n` final). Aucune migration des ledgers existants : les
  fichiers déjà écrits restent valides, les prochaines insertions n'ajoutent plus de ligne vide
  excédentaire.
- **API** : signatures publiques inchangées ; le refus d'une double cible est une nouvelle
  erreur `CoreError::Writer`.
- **GUI** : aucun changement d'écran ; les messages d'erreur d'écriture deviennent exacts (plus
  de doublon silencieux ni de « cible hors ledger » sur un chemin relatif).
