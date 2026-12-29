# Tasks: Interface GPUI par défaut

## 1. Setup et fondations ✅

- [x] 1.1 Ajouter la dépendance `gpui-kit` au crate `rpa-gui`
- [x] 1.2 Restructurer `crates/rpa-gui/src/` : créer `ui/gpui/` et `ui/tui/`
- [x] 1.3 Modifier `main.rs` pour parser `--tui` et router vers `run_tui()` ou `run_gpui()`
- [x] 1.4 Créer `run_gpui()` avec fenêtre GPUI native
- [x] 1.5 Vérifier que `rpa-gui --tui` fonctionne

## 2. Tableau de bord GPUI ✅ (8/8)

- [x] 2.1 Créer la vue GPUI `DashboardView`
- [x] 2.2 Réutiliser `viewmodel.rs` pour les calculs
- [x] 2.3 Affichage des soldes des comptes clés
- [x] 2.4 Jauges de plafond avec `Progress` gpui-kit
- [x] 2.5 Affichage du patrimoine net
- [x] 2.6 Tableau "Budget vs réel" avec `Table` gpui-kit
- [x] 2.7 Courbe du patrimoine avec `LineChart` gpui-kit
- [x] 2.8 Tests avec ledger d'exemple réel

## 3. Navigation et layout (simplifié)

- [x] 3.1 Barre de navigation avec `TabBar` gpui-kit + gestion des clics
- [ ] 3.2 Panels dockables (reporté — complexité gpui-base::dock)
- [ ] 3.3 Redimensionnement des panels (reporté)
- [ ] 3.4 Sauvegarde/restauration du layout (reporté)
- [ ] 3.5 Test ouverture simultanée (reporté)

## 4. Migration des autres écrans

- [x] 4.1 Migrer l'écran Journal en GPUI (Table gpui-kit)
- [ ] 4.2 Migrer l'écran Saisie en GPUI — **BLOQUÉ** : Input non interactifs
- [ ] 4.3 Migrer l'écran Budget en GPUI
- [ ] 4.4 Migrer l'écran Rapports en GPUI
- [ ] 4.5 Migrer l'écran Graphiques en GPUI
- [ ] 4.6 Migrer l'écran Git en GPUI
- [ ] 4.7 Migrer l'écran Import en GPUI
- [ ] 4.8 Migrer l'écran Épargne / Allocations en GPUI

## 5. Finalisation

- [ ] 5.1 Créer l'alias `rpa-tui` → `rpa-gui --tui`
- [ ] 5.2 Mettre à jour README.md
- [ ] 5.3 Exécuter `just check`
- [ ] 5.4 Tester le cycle complet

## Blocages connus

### Input GPUI non interactifs (4.2)
- Les `Input` de gpui-kit 1.2.0 ne reçoivent pas le focus clavier
- La souris se transforme en I-beam (cliquable) mais pas de focus
- FocusHandle ajouté sans effet
- **À investiguer** : bug gpui-kit, configuration Root, ou API différente

## Workflow follow-up

- Réviser ce change avec l'équipe avant implémentation
- Résoudre le blocage Input avant de continuer la phase 4
- Une fois implémenté et testé, archiver via `just archiver interface-gpui`
