# Tasks

## 1. Commande check (household-core)

- [x] 1.1 `check` : ne compter pour le code de sortie que les diagnostics de sévérité erreur, tout en
      affichant les avertissements (préfixe distinct) — vérifier : un ledger avec compte fermé non
      soldé (warning `E1004`) sort en 0, un ledger avec erreur fatale sort en 1
- [x] 1.2 Tests du binaire (`tests/` avec `env!("CARGO_BIN_EXE_household-cli")`) : ledger valide (0),
      avertissement seul (0 + avertissement affiché), erreur fatale (1), include manquant (1),
      usage invalide (2) — vérifier : `cargo test -p household-core --test cli` passe

## 2. Commande balances (household-core)

- [x] 2.1 Analyser les arguments indépendamment de l'ordre : chemin positionnel optionnel et
      `--date=AAAA-MM-JJ` reconnus dans les deux ordres ; option inconnue ou date invalide → code 2 —
      vérifier : test `balances --date=2026-01-01 <main>` et `balances <main> --date=2026-01-01`
      donnent les mêmes soldes
- [x] 2.2 Documenter l'usage (`USAGE` et `--help` implicite) avec l'ordre libre — vérifier : usage
      inchangé pour `check`

## 3. Hook et cohérence

- [x] 3.1 Vérifier que le repli `household-cli` du hook accepte un ledger porteur d'avertissements
      seulement, et refuse une erreur fatale — vérifier : test du hook sur un ledger scratch dans les
      deux cas
- [ ] 3.2 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [x] 3.3 Marqueurs `// spec:` sur les nouveaux scénarios — vérifier : `just verifier-specs`

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-verification-cli`) dans le dernier commit du change.
