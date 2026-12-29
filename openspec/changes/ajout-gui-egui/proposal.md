# Proposal

## Why

Le TUI ratatui est limité au terminal (clavier, texte). Ajouter une interface graphique native avec [egui](https://github.com/emilk/egui) offrirait une alternative moderne pour les utilisateurs qui préfèrent la souris et les composants graphiques riches (graphiques, tableaux interactifs). L'architecture **multi-processus** permet de lancer plusieurs instances de `rpa-egui` pour avoir plusieurs fenêtres indépendantes (ex: Journal + Budget + Saisie côte à côte).

## What Changes

- **Nouveau binaire `rpa-egui`** : application GUI egui/eframe, coexistant avec `rpa-tui`. Support du **multi-processus** : plusieurs instances peuvent tourner simultanément, chacune avec sa propre fenêtre.
- **Nouvelle crate `rpa-app`** : extraction du `worker.rs` et `viewmodel.rs` depuis `rpa-gui` vers une crate commune partagée par les deux UIs
- **Refactor `rpa-gui`** : adaptation pour utiliser `rpa-app` au lieu de ses propres `worker`/`viewmodel`
- **Lock fichier** : sérialisation des écritures entre instances pour éviter les corruptions du ledger
- **Watcher notify** : rechargement automatique du ledger quand un autre processus le modifie
- **Nouvelles specs** : capabilities décrivant le comportement du GUI egui (navigation, écrans, multi-instance)
- **Tests de non-régression** sur les deux UIs

## Capabilities

### New Capabilities

- `naviguer-application-egui` : navigation dans l'application GUI egui (onglets, retour, quitter, souris, multi-instance)
- `utiliser-ecrans-egui` : affichage des écrans métier via le GUI egui (tableau de bord, journal, saisie, budget, rapports, graphiques, git, import, épargne)

### Modified Capabilities

Aucune — les specs existantes décrivent le TUI et restent inchangées. Le GUI egui a ses propres specs.

## Impact

- **Nouvelles dépendances** : `egui`, `eframe` (glow pour le rendu), `fs2` (lock fichier)
- **Nouvelles crates** : `rpa-app` (commune), `rpa-egui` (GUI)
- **Crates modifiées** : `rpa-gui` (extraction worker/viewmodel)
- **Specs** : nouvelles specs egui
- **CI** : builder les deux binaires `rpa-tui` et `rpa-egui`
- **Release** : inclure `rpa-egui` dans les binaires distribués
