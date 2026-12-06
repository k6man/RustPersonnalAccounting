# Tasks

## 1. Dépendances

- [x] 1.1 `Cargo.toml` : les six `rustledger-*` en `=0.25.0`, `jiff = "1"`, et le commentaire
      d'en-tête pointant sur `docs/rustledger-0.25.md` — vérifier : `cargo metadata --format-version 1
      >/dev/null` et `cargo tree -d | grep -c '^jiff'` = 0 (plus de double jiff)
- [x] 1.2 `Cargo.lock` régénéré (`cargo update -p rustledger-core --precise 0.25.0` puis
      `cargo build` suffit ; ne pas laisser 0.24 dans le lock) — vérifier : `grep -c 'rustledger-.*0\.24'
      Cargo.lock` = 0 et `cargo tree -p rpa-core | grep rustledger` ne montre que 0.25.0

## 2. Adaptation au code des ruptures 0.25

- [x] 2.1 `Span` privé : `snapshot.rs:135` (`spanned.span.start`) et `writer.rs:473`
      (`span.start.min`) passent aux accesseurs `start()` — vérifier : `cargo build -p rpa-core`
- [x] 2.2 jiff 1 : `jiff::Zoned` → `jiff::ZonedDateTime` (`rpa-gui/src/worker.rs:903`,
      `rpa-gui/src/viewmodel.rs:876`) et `Timestamp::to_zoned(tz)` → `to_zoned_datetime(tz)`
      (`rpa-git/src/lib.rs:314`) — vérifier : `cargo build -p rpa-gui -p rpa-git`
- [x] 2.3 `Transaction::tags`/`links` deviennent des accesseurs : à l'écriture
      `set_tags(...)`/`set_links(...)` (`rpa-gui/src/saisie.rs`, construction du brouillon),
      à la lecture `.tags()`/`.links()` (`rpa-gui/src/viewmodel.rs`, `rpa-gui/tests/saisie.rs`)
      — vérifier : `cargo test -p rpa-gui --test saisie`
- [x] 2.4 Passer en revue les commentaires de code qui citent la 0.24
      (`rpa-core/src/snapshot.rs:246`, `allocations.rs:66`, `importer.rs:84`,
      `rpa-gui/src/viewmodel.rs:424`, `rpa-core/tests/importer.rs:3`,
      `rpa-gui/tests/import_gui.rs:100`, `examples/ledger/importers.toml:41`) : corriger le
      numéro de version quand l'affirmation reste vraie, la nuancer sinon — vérifier :
      `grep -rn "0\.24" crates/ examples/` ne renvoie plus que des références voulues

- [x] 2.5 `Snapshot::balances_at` rejoue la méthode de booking via le champ public
      `Ledger::booking_method` (0.25) au lieu de relire la chaîne d'option
      `options.booking_method` ; l'import `FromStr` devient inutile — vérifier :
      `cargo test -p rpa-core` (balances et golden inchangés)

## 3. Documentation

- [x] 3.1 `git mv docs/rustledger-0.24.md docs/rustledger-0.25.md`, puis mise à jour :
      version et date de publication, jiff 1 (et non 0.2), `Span` privé (`start()`/`end()`),
      `Transaction::tags`/`links`/`trailing_comments` en accesseurs + `TransactionExtras`,
      `PostingComments`, `Balance::tolerance` privée, `Open::booking` interné,
      `rustledger_booking::Padding` à la place du multiplicateur, ordre des diagnostics
      bean-check, note `#` seul interdit — vérifier : relecture, aucune section ne décrit 0.24
- [x] 3.2 Références croisées vers le fichier renommé : `AGENTS.md` (en-tête + section
      rustledger), `README.md:180`, `CONTRIBUTING.md:15`, `SECURITY.md:80-81`,
      `docs/ADR-001-rustledger-gpl3.md:17,30`, `THIRD_PARTY_LICENSES.md:15`,
      `openspec/project.md:11` — vérifier : `grep -rn "rustledger-0\.24" --include=*.md .
      -e` vide hors `openspec/changes/archive/`
- [x] 3.3 `AGENTS.md` : remplacer `=0.24.0` par `=0.25.0` dans la convention non négociable,
      actualiser l'exemple d'écart d'API (`Span`, accesseurs de transaction) et la note du CLI
      épinglé ; `rust-toolchain.toml:3` (commentaire MSRV) aligné — vérifier :
      `grep -rn "0\.24" AGENTS.md rust-toolchain.toml openspec/project.md` vide

## 4. CI

- [x] 4.1 `.github/workflows/ci.yml:67` : `cargo binstall -y rustledger@0.25.0`, commentaire
      d'épinglage mis à jour (CLI = version des bibliothèques) — vérifier :
      `ruby -ryaml -e 'YAML.load_file(".github/workflows/ci.yml")'` et le job `Ledger` vert
- [x] 4.2 Vérifier le ledger d'exemple au binaire 0.25 — déjà constaté vert en local
      (`rledger 0.25.0` Homebrew, `rledger check examples/ledger/main.beancount`) ; refaire le
      contrôle dans la CI après le changement de pin

## 5. Validation et clôture

- [x] 5.1 `just check` complet (fmt-check, clippy `-D warnings`, tests, `rledger check`,
      `openspec validate --all`, `verifier-specs`) — vérifier : vert
- [x] 5.2 Si un test échoue sur un comportement 0.25, l'ajouter comme test de non-régression et
      ouvrir un delta de spec dans ce change plutôt que d'assouplir l'assertion
- [x] 5.3 Commit sur `develop` : proposal et tasks **d'abord** (ce commit), puis le code et la
      doc dans le même enchaînement — message `Change migration-rustledger-025 — passer à
      rustledger 0.25.0`. Le change porte un `.openspec.yaml` (`skip_specs: true`) : aucune
      capability n'est modifiée
- [x] 5.4 `openspec archive 2026-12-06-migration-rustledger-025` dans le dernier commit, puis
      `openspec validate --all --strict` — vérifier : `openspec list` vide

## Hors périmètre

- Release (`Cargo.toml` version, `CHANGELOG.md`, tag `vX.Y.Z`) : geste séparé, après validation.
- Exploiter les nouveautés 0.25 (rapports à fenêtre `--from/--to`, BQL, gains de performance) :
  aucun besoin exprimé ; un change dédié le cas échéant.
- Renommer les crates ou changer d'ADR : ADR-001 reste en vigueur (`=0.25.0` épinglé).
- Éditer `openspec/specs/` à la main pour refléter la version : interdit par le dépôt.
