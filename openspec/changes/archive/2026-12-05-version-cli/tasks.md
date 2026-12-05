# Tasks

## 1. Option `--version` (rpa-core)

- [x] 1.1 `run` : reconnaître `--version` comme premier argument et, seul, afficher `rpa {version}`
      (`env!("CARGO_PKG_VERSION")`) sur la sortie standard avec le code 0, avant toute répartition de
      sous-commande et sans appeler la résolution du ledger ; avec un argument supplémentaire,
      afficher l'usage et sortir en 2 — vérifier : `cargo test -p rpa-core --test cli` passe
- [x] 1.2 `USAGE`, le commentaire de module (`//!`) et la doc de `run` décrivent la nouvelle option —
      vérifier : `rpa --version` avec et sans argument supplémentaire donne les sorties attendues
- [x] 1.3 Tests (`tests/cli.rs`) : `version_affiche_la_version_du_workspace` (code 0, `rpa` +
      `CARGO_PKG_VERSION` sur stdout), `version_sans_ledger_resolu_sort_en_zero` (`RPA_LEDGER` vers
      un chemin inexistant), `version_avec_argument_sort_en_deux` (code 2 + usage) — vérifier :
      `cargo test -p rpa-core --test cli` passe

## 2. Traçabilité et validation

- [x] 2.1 Marqueurs `// spec:` sur les trois scénarios (`Version affichée`, `Aucun ledger requis`,
      `Argument en trop`) — vérifier : `just verifier-specs` passe sans toucher à
      `openspec/specs-tests-non-couverts.txt`
- [x] 2.2 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [x] 2.3 Archive (`openspec archive 2026-12-05-version-cli`) dans le dernier commit du change, puis
      `openspec validate --all --strict` — vérifier : aucune capability en échec

## Hors périmètre

- Forme courte `-V`.
- `--version` sur `rpa-tui`.
- Version longue avec les dépendances (`--version` à la `cargo`).
