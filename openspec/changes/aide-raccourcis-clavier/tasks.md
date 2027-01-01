# Tasks: Système d'aide contextuelle des raccourcis clavier

## 1. Infrastructure de base

- [ ] 1.1 Créer le module `views/aide.rs` avec la structure `Raccourci` et `Categorie` et vérifier que le code compile
- [ ] 1.2 Ajouter l'état `aide_overlay: bool` dans `App` et vérifier que le code compile
- [ ] 1.3 Implémenter le routage de la touche `?` dans `App::on_key` (ouverture/fermeture de l'overlay) et vérifier avec un test

## 2. Exposition des raccourcis par onglet

- [ ] 2.1 Ajouter la fonction `raccourcis()` à `views/journal.rs` listant les raccourcis du Journal et vérifier avec un test
- [ ] 2.2 Ajouter la fonction `raccourcis()` à `views/dashboard.rs` listant les raccourcis du Tableau de bord et vérifier avec un test
- [ ] 2.3 Ajouter la fonction `raccourcis()` à `views/budget.rs` listant les raccourcis du Budget et vérifier avec un test
- [ ] 2.4 Ajouter la fonction `raccourcis()` aux vues Git, Import, Épargne, Configuration, Rapports, Graphiques et vérifier avec des tests
- [ ] 2.5 Créer la fonction globale `raccourcis_globaux()` dans `views/aide.rs` et vérifier avec un test

## 3. Rendu de l'overlay d'aide

- [ ] 3.1 Implémenter le rendu de l'overlay d'aide dans `views/aide.rs` (layout, groupes par catégorie) et vérifier avec un test de rendu
- [ ] 3.2 Intégrer l'overlay dans `App::ui()` pour s'afficher par-dessus le contenu et vérifier avec un test TUI
- [ ] 3.3 Gérer le scroll de l'overlay si le contenu dépasse la hauteur disponible et vérifier avec un test

## 4. Tests et documentation

- [ ] 4.1 Ajouter des tests TUI pour l'ouverture/fermeture de l'aide sur chaque onglet et vérifier que les tests passent
- [ ] 4.2 Ajouter des tests de rendu pour vérifier le contenu de l'overlay d'aide et vérifier que les tests passent
- [ ] 4.3 Mettre à jour la barre d'aide du bas pour mentionner `?` et vérifier avec un test
- [ ] 4.4 Mettre à jour `README.md` avec la documentation de la touche `?` et vérifier que la documentation est à jour
- [ ] 4.5 Exécuter `just check` et vérifier que tous les contrôles passent

## Workflow follow-up

- Archiver le change après revue et validation par l'utilisateur
- Mettre à jour `CHANGELOG.md` avec la nouvelle version
