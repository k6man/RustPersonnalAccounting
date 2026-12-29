# Proposal: Interface GPUI par défaut

## Why

L'application actuelle est un TUI (ratatui) qui nécessite de connaître les raccourcis clavier (Ctrl+1..9, F1..F9, q, Esc). Pour des utilisateurs non-techniques ou peu à l'aise avec le terminal, cette interface est difficile d'accès. De plus, le modèle "un seul onglet à la fois" limite la productivité : on ne peut pas consulter le journal pendant qu'on saisit une transaction.

GPUI (le framework GUI de Zed) permet de créer une interface graphique native avec :
- Des panels dockables et redimensionnables
- Plusieurs vues simultanées
- Une navigation à la souris native
- Un rendu GPU fluide

## What Changes

- **BREAKING**: Le binaire `rpa-gui` utilise GPUI par défaut au lieu de ratatui
- Nouveau flag `--tui` pour lancer l'interface TUI existante (conservée temporairement)
- Nouvel écran "Tableau de bord" en GPUI avec widgets interactifs
- Support de layouts multiples : dashboard principal, fenêtres séparées, layout customizable
- Le formulaire de saisie reste identique dans son approche
- Migration progressive : les autres écrans seront migrés un par un

## Capabilities

### New Capabilities
- `interface-gpui` : Interface graphique native GPUI — gestion des fenêtres, panels dockables, layout customizable, coexistence TUI/GUI

### Modified Capabilities
- `naviguer-application` : Remplacer les requirements TUI-spécifiques (Ctrl+1..9, Esc, q, restauration terminal) par des requirements GUI (souris, panels, fenêtres)
- `consulter-tableau-de-bord` : Adapter l'affichage du dashboard pour GPUI (widgets interactifs au lieu de texte terminal)

## Impact

- **Crates affectés** :
  - `rpa-gui` : Réécriture de l'UI en GPUI (app.rs, views/, main.rs)
  - `rpa-core`, `rpa-budget`, `rpa-git` : INCHANGÉS (logique métier préservée)
- **Nouvelles dépendances** : `gpui` (framework GUI)
- **Dépendances conservées** : `ratatui`, `crossterm` (pour le mode `--tui` temporaire)
- **Binaires** : `rpa-tui` devient un alias de `rpa-gui --tui`
- **Tests** : Les tests TUI existants sont conservés pour le mode `--tui` ; nouveaux tests GPUI à créer
