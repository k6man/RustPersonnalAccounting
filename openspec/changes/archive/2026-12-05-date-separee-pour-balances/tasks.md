# Tasks

## 1. Analyse des arguments (household-core)

- [x] 1.1 `parse_balances` : sur `--date`, consommer le **jeton suivant** comme valeur (même s'il
      commence par `-`), valeur absente → message « --date attend une date : --date AAAA-MM-JJ » et
      code 2 ; la forme collée `--date=…` n'est plus acceptée et affiche « forme attendue :
      --date AAAA-MM-JJ » ; ordre libre du chemin et de `--date` conservé, `--date` répétée toujours
      refusée — vérifier : `cargo test -p household-core --test cli` passe
- [x] 1.2 `USAGE`, le commentaire de module (`//!`) et la doc de `parse_balances` décrivent la forme
      unique — vérifier : aucune occurrence de `--date=` ne reste dans `crates/household-core/`
      hors tests de refus
- [x] 1.3 Tests (`tests/cli.rs`) : adapter les quatre tests qui passent `--date=…` (date invalide,
      date seule, chemin puis date dans les deux ordres) ; remplacer `balances_date_separee_donne_la_forme_attendue`
      par `balances_forme_collee_refusee` (code 2 + message donnant `--date AAAA-MM-JJ`) et
      `balances_date_sans_valeur_sort_en_deux` (code 2 + message) — vérifier : `cargo test -p household-core --test cli`
      passe

## 2. Traçabilité et validation

- [x] 2.1 Marqueurs `// spec:` sur les scénarios touchés (`Date invalide`, `Date seule`, `Chemin puis
      date`, `Forme collée refusée`, `Valeur manquante`) — vérifier : `just verifier-specs` passe
      sans toucher à `openspec/specs-tests-non-couverts.txt`
- [x] 2.2 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [x] 2.3 Archive (`openspec archive date-separee-pour-balances`) dans le dernier commit du change,
      puis `openspec validate --all --strict` — vérifier : aucune capability en échec

## Hors périmètre

- Accepter les deux formes à la fois (écarté explicitement : l'objet du change est d'en garder une).
- Une forme courte `-d` ou d'autres options de `balances`.
