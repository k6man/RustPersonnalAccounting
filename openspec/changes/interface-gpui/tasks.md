# Tasks: Interface GPUI par défaut

## 1. Setup et fondations

- [x] 1.1 Ajouter la dépendance `gpui` au crate `rpa-gui` et vérifier que `cargo build -p rpa-gui` compile
- [x] 1.2 Restructurer `crates/rpa-gui/src/` : créer `ui/gpui/` et `ui/tui/`, déplacer le code TUI existant dans `ui/tui/`
- [x] 1.3 Modifier `main.rs` pour parser `--tui` et router vers `run_tui()` ou `run_gpui()`
- [x] 1.4 Créer un stub `run_gpui()` qui affiche une fenêtre GPUI vide et vérifier que `rpa-gui` lance la fenêtre
- [x] 1.5 Vérifier que `rpa-gui --tui` lance toujours l'interface TUI existante

## 2. Tableau de bord GPUI (premier écran migré)

- [x] 2.1 Créer la vue GPUI `DashboardView` dans `ui/gpui/views/dashboard.rs`
- [x] 2.2 Réutiliser `viewmodel.rs` pour les calculs (soldes, patrimoine, budget vs réel)
- [x] 2.3 Implémenter l'affichage des soldes des comptes clés avec widgets GPUI
- [x] 2.4 Implémenter les jauges de plafond à trois états (normal/alerte/dépassement)
- [x] 2.5 Implémenter l'affichage du patrimoine net
- [x] 2.6 Implémenter le tableau "Budget vs réel du mois courant"
- [x] 2.7 Implémenter la courbe du patrimoine (graphique GPUI)
- [x] 2.8 Tester le dashboard GPUI avec le ledger d'exemple et vérifier l'affichage correct

## 3. Navigation et layout (version simplifiée)

- [x] 3.1 Créer la barre de navigation GPUI (barre horizontale avec boutons)
- [ ] 3.2 Implémenter l'ouverture de panels dockables (reporté — version complexe)
- [ ] 3.3 Implémenter le redimensionnement des panels à la souris (reporté)
- [ ] 3.4 Créer la sauvegarde/restauration du layout (reporté)
- [ ] 3.5 Tester l'ouverture simultanée de Dashboard + un deuxième panel (reporté)

## 4. Migration des autres écrans (progressive)

- [ ] 4.1 Migrer l'écran Journal en GPUI (table interactive)
- [ ] 4.2 Migrer l'écran Saisie en GPUI (formulaire)
- [ ] 4.3 Migrer l'écran Budget en GPUI
- [ ] 4.4 Migrer l'écran Rapports en GPUI
- [ ] 4.5 Migrer l'écran Graphiques en GPUI
- [ ] 4.6 Migrer l'écran Git en GPUI
- [ ] 4.7 Migrer l'écran Import en GPUI
- [ ] 4.8 Migrer l'écran Épargne / Allocations en GPUI

## 5. Finalisation

- [ ] 5.1 Créer l'alias `rpa-tui` → `rpa-gui --tui` dans Cargo.toml
- [ ] 5.2 Mettre à jour la documentation README.md pour mentionner les deux modes
- [ ] 5.3 Exécuter `just check` et vérifier que tous les tests passent
- [ ] 5.4 Tester le cycle complet : lancement GPUI, navigation, ouverture de panels multiples

## Workflow follow-up

- Réviser ce change avec l'équipe avant implémentation
- Une fois implémenté et testé, archiver via `just archiver interface-gpui`
