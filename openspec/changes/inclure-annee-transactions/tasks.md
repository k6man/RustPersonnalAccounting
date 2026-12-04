# Tasks

## 1. Writer (household-core)

- [x] 1.1 `transactions_include` / `annee_include` / `ensure_transactions_include` : détecter
      l'include manquant pour une année (include exact, glob d'année générique, année déjà
      mentionnée) et produire `main.beancount` avec l'include inséré trié — vérifier :
      `cargo test -p household-core include_annee_insere_trie_sans_doublon` passe
- [x] 1.2 `append_transactions` : ajouter la mutation de `main.beancount` à la mutation du lot
      (une seule pré-vérification, tout-ou-rien) — vérifier :
      `cargo test -p household-core append_annee_non_incluse_ajoute_include_et_relit` passe
- [x] 1.3 `replace_transaction` : même garantie quand la nouvelle date tombe dans une année non
      incluse — vérifier : `cargo test -p household-core replace_vers_annee_non_incluse_ajoute_include`
      passe
- [x] 1.4 `edit_ledger_files` : un patch qui laisse le contenu identique n'écrit pas le fichier
      (pas de `main.beancount` réécrit pour rien) — vérifier : tests de writer verts
- [x] 1.5 Tests : include ajouté trié, transaction relue dans le snapshot rechargé, include non
      dupliqué au second appel, glob générique respecté (test unitaire) — vérifier :
      `cargo test -p household-core` passe (10 tests dans `tests/writer.rs`)

## 2. Vérification et documentation

- [x] 2.1 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [x] 2.2 `openspec/GAPS.md` : écart « année non incluse » historisé, entrée ouverte retirée —
      vérifier : entrée d'historique datée
- [x] 2.3 `AGENTS.md` : la phrase « `main.beancount` … jamais édité » mentionne l'ajout d'include
      d'année de transactions — vérifier : phrase à jour

## Workflow follow-up

- Passer l'archive (`openspec archive inclure-annee-transactions`) dans le dernier commit du change.
