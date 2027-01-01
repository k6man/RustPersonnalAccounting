# Tasks: Filtres en overlay et hints clavier dans le Journal

## 1. État et routage

- [x] 1.1 Ajouter le champ `filtres_overlay: bool` dans `journal::UiState` et vérifier que le code compile
- [x] 1.2 Implémenter le routage de `/` pour ouvrir/fermer l'overlay de filtres dans `journal::on_key` et vérifier avec un test
- [x] 1.3 Implémenter la fermeture de l'overlay par `Esc` et vérifier avec un test

## 2. Rendu de l'overlay de filtres

- [x] 2.1 Créer le rendu de l'overlay de filtres (popup centré avec bordure) dans `journal.rs` et vérifier avec un test de rendu
- [x] 2.2 Intégrer l'overlay dans `App::ui()` pour s'afficher par-dessus le Journal et vérifier avec un test TUI
- [x] 2.3 Ajouter le badge « FILTRE ACTIF » quand un filtre est actif et l'overlay fermé et vérifier avec un test

## 3. Suppression des boutons et hints clavier

- [x] 3.1 Supprimer les boutons `[Modifier]` et `[Supprimer]` du rendu dans `journal::afficher` et vérifier avec un test
- [x] 3.2 Ajouter les hints clavier (« Entrée: modif · Suppr: suppr · /: filtres · ?: aide ») sur deux lignes et vérifier avec un test de rendu
- [x] 3.3 Supprimer les zones cliquables des boutons dans `app.rs` et vérifier que le code compile

## 4. Tests et documentation

- [x] 4.1 Mettre à jour les tests TUI existants pour refléter l'overlay de filtres et vérifier que les tests passent
- [x] 4.2 Ajouter des tests pour les hints clavier et l'overlay et vérifier que les tests passent
- [x] 4.3 Mettre à jour `README.md` avec la documentation de l'overlay de filtres
- [x] 4.4 Exécuter `just check` et vérifier que tous les contrôles passent

## Workflow follow-up

- Archiver le change après revue et validation par l'utilisateur
- Mettre à jour `CHANGELOG.md` avec la nouvelle version
