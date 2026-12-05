# Tasks

## 1. Historique du ledger résolu (household-gui, household-git)

- [x] 1.1 `worker::git_donnees` : filtrer l'historique sur les chemins du ledger résolu (`main.beancount`,
      `transactions`, `budgets`) au lieu de `Some("ledger")` — vérifier :
      `cargo test -p household-gui --test rapports_git` passe
- [x] 1.2 `household_git::historique` : accepter plusieurs préfixes de chemin (le commit est retenu
      s'il touche au moins un chemin) — vérifier : un test sur un dépôt dont le ledger est à la
      racine liste les commits touchant `transactions/`
- [x] 1.3 Dépôt sans aucun commit : historique vide, `disponible = true`, aucun message d'erreur —
      vérifier : test sur un dépôt fraîchement initialisé

## 2. Résumé de diff (household-git)

- [x] 2.1 `resume_diff` : `show_untracked_content(true)` (et `recurse_untracked_dirs`) pour compter
      les lignes d'un fichier non suivi — vérifier : test `transactions/2026/06.beancount` non suivi
      → `insertions > 0`
- [x] 2.2 Vérifier que les fichiers suivis modifiés gardent les mêmes statistiques (non-régression) —
      vérifier : `cargo test -p household-git`

## 3. Statut et commit (household-git, household-gui)

- [x] 3.1 `statut` : exposer `Status::CONFLICTED` (état dédié) et `Status::TYPECHANGE` (modifié) au
      lieu de les retirer — vérifier : test de fusion en conflit
- [x] 3.2 `commit` / worker : refuser le commit tant qu'une entrée est en conflit, avec un motif
      explicite affiché par l'écran Git — vérifier : test d'appel avec index non fusionné
- [x] 3.3 `worker::git_resultat` : prendre le verrou d'écriture du ledger (ou exposer celui de
      `household-core`) autour de validation → indexation → commit, et retirer la promesse TOCTOU
      de la documentation si le verrou n'est pas retenu — vérifier : test d'écriture concurrente ou
      doc de `commit` sans mention mensongère

## 4. Message suggéré (household-git)

- [x] 4.1 Extraire le mois sans `&fichier[..2]` (validation ASCII des deux premiers octets ou
      `char_indices`) : un nom non ASCII produit le message générique au lieu de paniquer —
      vérifier : test `transactions/2026/€.beancount`
- [x] 4.2 Accorder le pluriel des branches « budgets » et « mise à jour » pour un seul fichier —
      vérifier : test `(1 fichier)` pour un budget seul

## 5. Vérification

- [ ] 5.1 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [x] 5.2 Marqueurs `// spec:` ajoutés sur les nouveaux scénarios et dette régénérée si besoin —
      vérifier : `just verifier-specs`

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-ecran-git`) dans le dernier commit du change.
