# Tasks

## 1. Writer (household-core)

- [ ] 1.1 `transactions_include_annee` / `ensure_transactions_include` : détecter l'include
      manquant pour une année (include exact, glob d'année générique), et produire le texte de
      `main.beancount` avec l'include inséré trié par année — vérifier :
      `cargo test -p household-core write_year` passe
- [ ] 1.2 `append_transactions` : ajouter la mutation de `main.beancount` à la mutation du lot
      (une seule pré-vérification, tout-ou-rien) — vérifier :
      `cargo test -p household-core append_transactions_inclut_l_annee` passe
- [ ] 1.3 `replace_transaction` : même garantie quand la nouvelle date tombe dans une année non
      incluse — vérifier : `cargo test -p household-core replace_vers_annee_non_incluse` passe
- [ ] 1.4 `edit_ledger_files` : ne pas réécrire un fichier dont le contenu est identique (pas de
      `main.beancount` touché pour rien) — vérifier : les tests de writer restent verts
- [ ] 1.5 Tests : include ajouté trié, transaction relue dans le snapshot rechargé, include non
      dupliqué au second appel, glob générique `transactions/*/*.beancount` respecté — vérifier :
      tests verts

## 2. Vérification et documentation

- [ ] 2.1 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`) — vérifier : vert
- [ ] 2.2 `openspec/GAPS.md` : retirer l'écart devenu corrigé et l'historiser — vérifier :
      entrée d'historique datée
- [ ] 2.3 `AGENTS.md` : la phrase « `main.beancount` … jamais édité » mentionne l'ajout d'include
      d'année de transactions — vérifier : phrase à jour

## Workflow follow-up

- Passer l'archive (`openspec archive inclure-annee-transactions`) dans le dernier commit du change.
