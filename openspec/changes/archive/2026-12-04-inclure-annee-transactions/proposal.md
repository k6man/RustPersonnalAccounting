# Proposal

## Why

`main.beancount` inclut les transactions **par année** (`include "transactions/AAAA/*.beancount"`).
Une écriture datée d'une année non incluse — premier import de janvier d'une nouvelle année —
crée donc un fichier mensuel que le loader ne lit pas : l'écriture est annoncée comme réussie,
mais la transaction n'est ni validée par la pré-vérification du ledger réel ni visible dans
l'application. C'est l'écart ouvert « Écriture dans une année non incluse » de
`openspec/GAPS.md`, et il contredit `garantir-integrite-ecritures`.

## What Changes

- Le writer de transactions garantit l'include de l'année du fichier mensuel cible :
  `include "transactions/AAAA/*.beancount"` est ajouté à `main.beancount` dans la **même**
  mutation atomique que le fichier mensuel (verrou, pré-vérification scratch, rename,
  revalidation).
- L'include est inséré trié par année parmi les includes de transactions, jamais dupliqué, et
  n'est pas ajouté quand un glob d'année générique (`transactions/*/*.beancount`) couvre déjà
  l'année.
- Un patch qui ne change pas le contenu d'un fichier n'est plus réécrit (pas de `main.beancount`
  réécrit à l'identique à chaque transaction).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `garantir-integrite-ecritures` : le scénario « Fichier mensuel inexistant » précise que
  `main.beancount` reste intact **parce que** l'année est déjà incluse ; un scénario
  « Année non incluse » couvre l'ajout de l'include dans la mutation.

## Impact

- **Crates touchées** : `household-core` (`writer::append_transactions`,
  `writer::replace_transaction`, `writer::edit_ledger_files`), tests `writer.rs`.
- **Format ledger** : `main.beancount` peut gagner une ligne `include` lors d'une écriture
  (seule édition légitime, comme pour les budgets et les allocations).
- **GUI** : aucun changement d'écran ; le message d'écriture reste le fichier mensuel.
