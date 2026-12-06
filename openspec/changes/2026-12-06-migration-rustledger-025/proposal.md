# Proposal

## Why

Les bibliothèques `rustledger-*` sont épinglées `=0.24.0` et le CLI `rledger` de la CI l'est
aussi, uniquement pour rester aligné. La 0.25.0 (publiée le 2026-12-06) casse cette symétrie :

- `rledger` 0.25.0 est déjà installé localement (Homebrew), donc la recette et la CI ne
  valident plus le même binaire. L'écart est réel, pas théorique : depuis 0.25, une ligne `#`
  seule est une erreur de parse (la CI avait cassé là-dessus).
- Les bibliothèques 0.25.0 exigent **jiff 1.x**, alors que le workspace est en `jiff = "0.2"`.
  Les deux versions cohabitent et `NaiveDate` (jiff 1, ré-exporté par `rustledger-core`) n'est
  plus le même type que notre `jiff::Span` : toute arithmétique de date cesse de compiler
  (`duplicate.rs`, duplication d'année).
- Plusieurs types publics ont changé (`Span` privé, `Transaction::tags`/`links` devenus des
  accesseurs, `Open::booking` interné, tolérance de `Balance` privée) : rester en 0.24 fige le
  code sur une API qui n'évolue plus, alors que les correctifs de conformité beancount (ordre
  des diagnostics bean-check, attributs BQL, pads/`Padding`) n'arriveront que par la montée.

## What Changes

- `Cargo.toml` : les six crates `rustledger-*` passent de `=0.24.0` à **`=0.25.0`**, et `jiff`
  de `"0.2"` à **`"1"`** (contrainte transitive de `rustledger-core`/`-budget`/`-loader` :
  garder 0.2 duplique le crate et désaccorde les types de date). `Cargo.lock` régénéré.
- Adaptations mécaniques imposées par l'API 0.25 (recensées par une reconnaissance de
  compilation sur une copie hors dépôt, tests verts) :
  - `span.start` → `span.start()` (`rpa-core/src/snapshot.rs`, `writer.rs`) ;
  - jiff 1 : `jiff::Zoned` → `jiff::ZonedDateTime` (`worker.rs`, `viewmodel.rs`),
    `Timestamp::to_zoned` → `to_zoned_datetime` (`rpa-git/src/lib.rs`) ;
  - `Transaction::tags`/`links` : écriture par `set_tags`/`set_links` (`saisie.rs`), lecture
    par `.tags()`/`.links()` (`viewmodel.rs`, `tests/saisie.rs`).
- CI (`.github/workflows/ci.yml`) : `cargo binstall -y rustledger@0.25.0`, avec la note
  d'épinglage mise à jour — CLI et bibliothèques redeviennent la **même** version.
- `docs/rustledger-0.24.md` → `docs/rustledger-0.25.md` : notes réécrites pour la 0.25
  (jiff 1, `Span` privé, accesseurs `tags`/`links`/`comments`, `Balance::tolerance`,
  `Open::booking` interné, ordre des diagnostics, `Padding`), avec les références croisées
  ajustées (`AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/ADR-001`,
  `THIRD_PARTY_LICENSES.md`, `openspec/project.md`, `rust-toolchain.toml`).

## Décisions

- **Une seule version, bibliothèques et CLI** : l'épinglage de la CI sur 0.24.0 était un
  contournement ; il disparaît avec la montée. `=0.25.0` reste épinglé exactement (ADR-001
  inchangé sur le fond : API instable, pas de `cargo update` sans lecture du CHANGELOG).
- **jiff 1 subi, pas choisi** : ce n'est pas une préférence, c'est l'identité des types. Deux
  jiff dans l'arbre rendraient `NaiveDate` et `Span` incompatibles ; on aligne le workspace.
- **Aucun changement de comportement attendu** : la correction du ledger d'exemple (`#` nus)
  est déjà faite et valide le fichier en 0.24 **comme** en 0.25. Les scripts, le format du
  ledger, les préférences et les codes de sortie ne bougent pas.
- **Pas de nouvelle capability ni de delta de spec** : mise à jour de dépendance et adaptation
  interne. Si un écart de comportement apparaît à l'implémentation (ordre des diagnostics de
  `rpa check`, par exemple), il faudra un delta dans ce même change — pas une correction
  silencieuse.
- **Pas de release dans ce change** : le bump de version et le tag sont un geste distinct,
  décidé après validation.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : comportements identiques. La spec `valider-et-versionner` (commande `check`, hook)
reste vraie telle quelle — codes de sortie et sémantique inchangés.

## Impact

- **Dépendances** : `rustledger-*` 0.24.0 → 0.25.0, `jiff` 0.2 → 1.x, plus les transitives
  (`rustledger-plugin`, `-ops`, `-plugin-types`) ; `Cargo.lock` régénéré.
- **Crates touchées** : `rpa-core` (2 fichiers), `rpa-git` (1), `rpa-gui` (3 fichiers + 1 test).
- **Format ledger / préférences / CLI** : aucun changement.
- **MSRV** : 0.25 exige rustc 1.97 ; le workspace est en `rust-version = "1.98"` — inchangé.
- **Risque** : l'ordre des diagnostics et certaines options beancount changent en 0.25
  (conformité bean-check). Les tests existants couvrent le rendu de `rpa check` ; un écart
  résiduel se traite par un test de non-régression dans ce change.
