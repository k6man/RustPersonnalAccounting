# Tasks: Saisie rapide en overlay dans le Journal

## 1. Configuration — ajout du champ compte d'équilibrage

- [ ] 1.1 Ajouter le champ `compte_equilibrage_defaut` au structure `Config` dans `crates/rpa-gui/src/config.rs` et vérifier que la lecture/écriture TOML fonctionne
- [ ] 1.2 Ajouter la validation du compte d'équilibrage (existe, ouvert à la date courante) et vérifier avec un test unitaire

## 2. Suppression de l'onglet Saisie

- [x] 2.1 Supprimer `Onglet::Saisie` de l'enum `Onglet` dans `crates/rpa-gui/src/app.rs` et vérifier que le code compile
- [x] 2.2 Mettre à jour `Onglet::TOUS`, `libelle()`, `depuis_env()` pour refléter 9 onglets sans Saisie mais avec Configuration
- [x] 2.3 Supprimer les références à `saisie` dans `app.rs` (champs, handlers clavier, rendu) et vérifier que le code compile

## 3. Overlay de saisie dans le Journal

- [x] 3.1 Créer un état `overlay_saisie: Option<SaisieUiState>` dans `App` et vérifier que le code compile
- [x] 3.2 Implémenter l'ouverture de l'overlay sur touche `n` dans le Journal et vérifier avec un test TUI
- [x] 3.3 Adapter `views/saisie.rs` pour le rendu en overlay (layout compact, Flag à droite de Date) et vérifier avec un test de rendu
- [x] 3.4 Implémenter les champs repliables Tags/Liens (touche `Ctrl+E`) et vérifier avec un test TUI
- [x] 3.5 Pré-remplir la 2ème ligne de posting avec `compte_equilibrage_defaut` et vérifier avec un test
- [x] 3.6 Implémenter la fermeture de l'overlay (Esc = annuler, Entrée = enregistrer) et vérifier avec des tests TUI

## 4. Nouvel onglet Configuration

- [x] 4.1 Créer `views/configuration.rs` avec le formulaire d'édition des préférences et vérifier que le code compile
- [x] 4.2 Implémenter l'onglet Configuration dans `app.rs` (rendu, clavier, souris) et vérifier avec un test TUI
- [x] 4.3 Implémenter la validation du compte d'équilibrage avant sauvegarde et vérifier avec un test
- [x] 4.4 Implémenter la sauvegarde atomique des préférences et vérifier avec un test

## 5. Mise à jour des tests et de la documentation

- [x] 5.1 Mettre à jour les tests TUI existants pour refléter la suppression de l'onglet Saisie et vérifier que `cargo test -p rpa-gui` passe
- [x] 5.2 Ajouter des tests pour l'overlay de saisie dans le Journal et vérifier que les nouveaux tests passent
- [x] 5.3 Ajouter des tests pour l'onglet Configuration et vérifier que les nouveaux tests passent
- [x] 5.4 Mettre à jour `README.md` et `docs/screenshots/` pour refléter les nouveaux onglets et l'overlay
- [x] 5.5 Exécuter `just check` et vérifier que tous les contrôles passent

## Workflow follow-up

- Archiver le change après revue et validation par l'utilisateur
- Mettre à jour `CHANGELOG.md` avec la nouvelle version
