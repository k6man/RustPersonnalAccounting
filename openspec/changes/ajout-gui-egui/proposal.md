# Proposal

## Why

Le TUI ratatui est limité au terminal (clavier, texte). Ajouter une interface graphique native avec [egui](https://github.com/emilk/egui) offrirait une alternative moderne pour les utilisateurs qui préfèrent la souris et les composants graphiques riches (graphiques, tableaux interactifs). Les deux binaires coexisteraient, partageant la logique métier.

## What Changes

- **Nouveau binaire `rpa-egui`** : application GUI egui/eframe, coexistant avec `rpa-tui`
- **Nouvelle crate `rpa-app`** : extraction du `worker.rs` et `viewmodel.rs` depuis `rpa-gui` vers une crate commune partagée par les deux UIs
- **Refactor `rpa-gui`** : adaptation pour utiliser `rpa-app` au lieu de ses propres `worker`/`viewmodel`
- **Nouvelles specs** : capabilities décrivant le comportement du GUI egui (navigation, écrans)
- **Tests de non-régression** sur les deux UIs

## Capabilities

### New Capabilities

- `naviguer-application-egui` : navigation dans l'application GUI egui (onglets, retour, quitter, souris)
- `utiliser-ecrans-egui` : affichage des écrans métier via le GUI egui (tableau de bord, journal, saisie, budget, rapports, graphiques, git, import, épargne)

### Modified Capabilities

Aucune — les specs existantes décrivent le TUI et restent inchangées. Le GUI egui a ses propres specs.

## Impact

- **Nouvelles dépendances** : `egui`, `eframe` (wgpu/glow pour le rendu)
- **Nouvelles crates** : `rpa-app` (commune), `rpa-egui` (GUI)
- **Crates modifiées** : `rpa-gui` (extraction worker/viewmodel)
- **Specs** : nouvelles specs egui + généralisation de `naviguer-application`
- **CI** : builder les deux binaires `rpa-tui` et `rpa-egui`
- **Release** : inclure `rpa-egui` dans les binaires distribués
