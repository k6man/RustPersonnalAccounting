# Proposal

## Why

Le projet s'appelle RustPersonnalAccounting, mais le binaire en ligne de commande s'appelle
`household-cli` : il a hérité du préfixe des crates (`household-core`, `household-budget`,
`household-gui`, `household-git`). C'est le seul nom que l'utilisateur **tape**, dans le hook
`pre-commit`, dans la doc et dans les scripts — et il ne dit rien du projet.

Le préfixe `rpa` (RustPersonnalAccounting) est déjà celui des variables d'environnement et des
chemins de configuration (`RPA_LEDGER`, `~/.config/RustPersonnalAccounting`) : la commande doit
suivre la même convention.

## What Changes

- Le binaire `household-cli` devient **`rpa`** : `rpa check [<main.beancount>]` et `rpa balances
  [<main.beancount>] [--date AAAA-MM-JJ]`. Le renommage porte sur le fichier
  `crates/household-core/src/bin/household-cli.rs` → `src/bin/rpa.rs` (le nom du binaire est dérivé
  du nom de fichier : pas d'entrée `[[bin]]` à ajouter).
- Tous les appelants suivent : hook `githooks/pre-commit` (repli quand `rledger` est absent),
  recette `just check-ledger`, tests d'intégration (`CARGO_BIN_EXE_rpa`), et la documentation
  (`AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `docs/ADR-002`, doc de `household-core`).
- Les requirements `valider-et-versionner` qui nomment la commande (« Commande check », « Commande
  balances », « Hook pre-commit ») sont mis à jour dans le même change.

## Décisions

- **Les crates gardent leur nom** (`household-core` et compagnie) : ils ne sont pas des binaires et
  ne sont pas tapés par l'utilisateur ; les renommer toucherait toutes les déclarations `use
  household_core::…` sans bénéfice visible. Un renommage de crates serait un change séparé.
- **`compta-foyer`** (binaire de la TUI) ne porte pas le préfixe `household` : il ne bouge pas.
- **Pas d'alias de compatibilité** (`household-cli` en symlink ou second `[[bin]]`) : le binaire
  n'est pas distribué (tag `v0.1.0`, pas de push), l'alias créerait deux noms à maintenir, ce que le
  change `date-separee-pour-balances` vient justement de refuser côté options.
- Le renommage est **mécanique** : `household-cli` → `rpa` partout où le nom de la commande apparaît
  (sorties d'usage, messages d'erreur, doc des modules).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `valider-et-versionner` : « Commande check », « Commande balances » et « Hook pre-commit » nomment
  `rpa` au lieu de `household-cli`. Comportements, codes de sortie et scénarios inchangés.

## Impact

- **Crates touchées** : `household-core` seulement (binaire + tests + doc de module), plus le hook,
  le justfile et la doc racine.
- **Format ledger / préférences** : aucun changement (les chemins `RPA_LEDGER` et
  `~/.config/RustPersonnalAccounting` gardent leur nom).
- **Compatibilité** : rupture pour qui appelle `household-cli` à la main ou dans un script local ;
  le hook du dépôt (et des dépôts de ledger attachés via `just setup-ledger`) est mis à jour par ce
  commit, donc rien à refaire côté utilisateur.
