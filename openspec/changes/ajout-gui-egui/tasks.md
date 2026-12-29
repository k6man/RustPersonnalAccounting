# Tasks

## 1. Préparation : crate commune `rpa-app`

- [x] 1.1 Créer la crate `crates/rpa-app` avec `Cargo.toml` et `src/lib.rs` — vérifier que `cargo build -p rpa-app` réussit
- [x] 1.2 Extraire `worker.rs` de `rpa-gui/src/worker.rs` vers `rpa-app/src/worker.rs` en le render `pub` — vérifier que les imports dans `rpa-gui` sont mis à jour
- [x] 1.3 Extraire `viewmodel.rs` de `rpa-gui/src/viewmodel.rs` vers `rpa-app/src/viewmodel.rs` en le render `pub` — vérifier que les imports dans `rpa-gui` sont mis à jour
- [x] 1.4 Adapter `rpa-gui/Cargo.toml` pour dépendre de `rpa-app` (path dependency) — vérifier que `cargo build -p rpa-gui` réussit
- [x] 1.5 Adapter `rpa-gui/src/app.rs` et `rpa-gui/src/main.rs` pour importer depuis `rpa_app` au lieu de modules locaux — vérifier que `cargo test -p rpa-gui` passe
- [ ] 1.6 Exécuter `just check` et vérifier que tous les tests passent

## 2. Scaffold : crate `rpa-egui`

- [x] 2.1 Créer `crates/rpa-egui/Cargo.toml` avec les dépendances `egui`, `eframe`, `fs2`, `rpa-app`, `rpa-core`, `rpa-budget`, `rpa-git` — vérifier que `cargo build -p rpa-egui` réussit
- [x] 2.2 Ajouter `egui`, `eframe`, `fs2` aux `[workspace.dependencies]` du `Cargo.toml` racine — vérifier que `cargo build --workspace` réussit
- [x] 2.3 Créer `crates/rpa-egui/src/main.rs` avec un point d'entrée eframe minimal (fenêtre vide) — vérifier que `cargo run -p rpa-egui` ouvre une fenêtre
- [x] 2.4 Créer `crates/rpa-egui/src/app.rs` avec la structure de base (état, boucle egui) — vérifier que le code compile
- [x] 2.5 Créer `crates/rpa-egui/src/views/mod.rs` — vérifier que le module est déclaré
- [x] 2.6 Implémenter le **lock fichier** dans `app.rs` : acquire/release avant/après chaque écriture — vérifier que deux instances ne peuvent pas écrire simultanément
- [x] 2.7 Implémenter le **watcher notify** dans `app.rs` : surveillance du ledger avec rechargement auto — vérifier que les modifications externes déclenchent un reload
- [x] 2.8 Implémenter le **clic droit sur les onglets** : détecter le clic droit dans la barre d'onglets et lancer un nouveau processus `rpa-egui` avec `COMPTA_ECRAN=<onglet>` — vérifier que le clic droit lance bien une nouvelle instance
- [ ] 2.9 Exécuter `just check` et vérifier que tous les tests passent

## 3. Portage vue par vue

### 3.1 Dashboard

- [ ] 3.1.1 Créer `crates/rpa-egui/src/views/dashboard.rs` avec le rendu egui du tableau de bord (soldes, jauges, patrimoine, budget vs réel, courbe) — vérifier que l'écran s'affiche dans `rpa-egui`
- [ ] 3.1.2 Ajouter les tests de rendu egui pour le dashboard — vérifier que `cargo test -p rpa-egui` passe

### 3.2 Journal

- [ ] 3.2.1 Créer `crates/rpa-egui/src/views/journal.rs` avec le rendu egui du journal (tableau des transactions, filtre) — vérifier que l'écran s'affiche
- [ ] 3.2.2 Ajouter les tests de rendu egui pour le journal — vérifier que `cargo test -p rpa-egui` passe

### 3.3 Saisie

- [ ] 3.3.1 Créer `crates/rpa-egui/src/views/saisie.rs` avec le formulaire egui de saisie de transaction — vérifier que l'écran s'affiche et que la sauvegarde fonctionne
- [ ] 3.3.2 Ajouter les tests de rendu egui pour la saisie — vérifier que `cargo test -p rpa-egui` passe

### 3.4 Budget

- [ ] 3.4.1 Créer `crates/rpa-egui/src/views/budget.rs` avec la grille egui des budgets — vérifier que l'écran s'affiche
- [ ] 3.4.2 Ajouter les tests de rendu egui pour le budget — vérifier que `cargo test -p rpa-egui` passe

### 3.5 Rapports

- [ ] 3.5.1 Créer `crates/rpa-egui/src/views/rapports.rs` avec les graphiques egui des rapports — vérifier que l'écran s'affiche
- [ ] 3.5.2 Ajouter les tests de rendu egui pour les rapports — vérifier que `cargo test -p rpa-egui` passe

### 3.6 Graphiques

- [ ] 3.6.1 Créer `crates/rpa-egui/src/views/graphiques.rs` avec les graphiques egui interactifs — vérifier que l'écran s'affiche
- [ ] 3.6.2 Ajouter les tests de rendu egui pour les graphiques — vérifier que `cargo test -p rpa-egui` passe

### 3.7 Git

- [ ] 3.7.1 Créer `crates/rpa-egui/src/views/git.rs` avec le statut git et le bouton commit — vérifier que l'écran s'affiche
- [ ] 3.7.2 Ajouter les tests de rendu egui pour git — vérifier que `cargo test -p rpa-egui` passe

### 3.8 Import

- [ ] 3.8.1 Créer `crates/rpa-egui/src/views/import.rs` avec l'interface egui d'import de relevé — vérifier que l'écran s'affiche
- [ ] 3.8.2 Ajouter les tests de rendu egui pour l'import — vérifier que `cargo test -p rpa-egui` passe

### 3.9 Épargne / Allocations

- [ ] 3.9.1 Créer `crates/rpa-egui/src/views/epargne_allocations.rs` avec la vue egui de l'épargne — vérifier que l'écran s'affiche
- [ ] 3.9.2 Ajouter les tests de rendu egui pour l'épargne — vérifier que `cargo test -p rpa-egui` passe

## 4. Tests multi-instance

- [x] 4.1 Écrire un test d'intégration qui lance deux instances de `rpa-egui` et vérifie que le lock fichier bloque les écritures concurrentes — vérifier que le test passe
- [x] 4.2 Écrire un test d'intégration qui modifie le ledger depuis une instance et vérifie que l'autre instance se recharge via le watcher — vérifier que le test passe

## 5. Intégration et distribution

- [x] 5.1 Ajouter le binaire `rpa-egui` au `Cargo.toml` racine (section `[[bin]]`) — vérifier que `cargo install --git` installe les deux binaires
- [x] 5.2 Mettre à jour `.github/workflows/ci.yml` pour builder `rpa-egui` en plus de `rpa-tui` — vérifier que la CI passe
- [x] 5.3 Mettre à jour `.github/workflows/release.yml` pour inclure `rpa-egui` dans les binaires de release — vérifier la configuration
- [x] 5.4 Mettre à jour `README.md` pour documenter les deux binaires et l'usage multi-instance — vérifier que la documentation est à jour
- [x] 5.5 Mettre à jour `CONTRIBUTING.md` avec les commandes de développement pour les deux UIs — vérifier que la documentation est à jour
- [x] 5.6 Exécuter `just check` et vérifier que tous les tests passent sur les deux UIs

## Workflow follow-up

- Archiver le change après relecture humaine et validation des tâches
- Vérifier que `just archiver ajout-gui-egui` fusionne les specs dans `openspec/specs/`
