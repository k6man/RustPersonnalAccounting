# Tasks

## 1. Import utilisable après succès (M10)

- [ ] 1.1 `reset_apres_ecriture` remet `en_chargement = false`, efface l'erreur et pose un message
      de succès — vérifier : après un `Ecrit`, l'onglet Import n'est plus en chargement
- [ ] 1.2 Test de vue : import réussi puis retour sur l'onglet → écran utilisable, Échap n'annonce
      pas « import annulé »

## 2. Préférences corrompues préservées (M11)

- [ ] 2.1 `Config::charger_de` marque le fichier illisible ; `sauver_vers` refuse de l'écraser avec
      un message citant le chemin — vérifier : le contenu fautif est identique après une tentative
      de sauvegarde
- [ ] 2.2 L'application affiche le diagnostic (flash ou bannière) au démarrage — test unitaire de
      `Config` et test de buffer du message

## 3. Terminal restauré (M14)

- [ ] 3.1 Garde `Drop` autour de `enable_raw_mode`/écran alterné/souris, chaque restauration
      indépendante — vérifier : compilation et test unitaire du garde (idempotence)
- [ ] 3.2 `std::panic::set_hook` chaînant le hook précédent — vérifier : revue de code et test
      manuel en terminal (Ctrl+C et panic simulée)

## 4. Budget borné (M17)

- [ ] 4.1 `BudgetGrid::build` sans `expect` : année hors bornes → grille vide — vérifier : test
      `budget_gui`/`rpa-budget` avec une année extrême
- [ ] 4.2 `month_start_exclusive(0)` et `(13)` → `None` — vérifier : test unitaire `grid.rs`
- [ ] 4.3 ↓ au-delà de la dernière ligne visible fait défiler d'une ligne — vérifier : test de vue

## 5. Vérification

- [ ] 5.1 Marqueurs `// spec:` posés, `just verifier-specs-dette`, `just check` vert, tâches
      cochées, `openspec archive durcir-ui-robustesse`
