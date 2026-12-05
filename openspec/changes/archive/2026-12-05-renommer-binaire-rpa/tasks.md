# Tasks

## 1. Binaire (household-core)

- [x] 1.1 `git mv crates/household-core/src/bin/household-cli.rs crates/household-core/src/bin/rpa.rs`
      ; doc de module et `USAGE` alignés sur `rpa` ; aucun `[[bin]]` dans `Cargo.toml` (le nom vient
      du fichier) — vérifier : `cargo build -p household-core` produit `target/debug/rpa` et plus
      `household-cli`
- [x] 1.2 Tests d'intégration (`tests/cli.rs`) : `env!("CARGO_BIN_EXE_rpa")` et messages — vérifier :
      `cargo test -p household-core --test cli` passe (12 tests)

## 2. Appelants et documentation

- [x] 2.1 Hook `githooks/pre-commit` (repli) et recette `just check-ledger` : `--bin rpa` — vérifier :
      `cargo run -q -p household-core --bin rpa -- check examples/ledger/main.beancount` sort en 0
- [x] 2.2 Doc : `AGENTS.md` (commandes de validation + carte des crates), `README.md`,
      `CONTRIBUTING.md`, `docs/ADR-002-git2-validation-app.md`, doc de `src/lib.rs` et
      `src/resolution.rs` — vérifier : `grep -rn "household-cli"` ne renvoie plus rien hors
      `openspec/changes/archive/`

## 3. Specs et validation

- [x] 3.1 Deltas `valider-et-versionner` (« Commande check », « Commande balances », « Hook
      pre-commit ») : le nom de la commande devient `rpa`, comportements inchangés — `openspec
      validate --all --strict` vert
- [x] 3.2 `just check` complet — vérifier : vert
- [x] 3.3 `openspec archive renommer-binaire-rpa` dans le dernier commit du change — vérifier :
      `openspec list` vide et `openspec validate --all --strict` vert

## Hors périmètre

- Renommer les crates (`household-core` → `rpa-core`, etc.) : aucun effet utilisateur, change séparé.
- Alias de compatibilité `household-cli` : écarté (deux noms à maintenir).
- `compta-foyer` : ne porte pas le préfixe `household`.
