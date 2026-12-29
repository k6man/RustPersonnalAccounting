# Spec Delta: interface-gpui

## Purpose

Fournit une interface graphique native (GPUI) accessible aux non-utilisateurs du terminal, avec support de panels dockables, fenêtres multiples et layout customizable, tout en conservant le TUI existant en mode dégradé.

## ADDED Requirements

### Requirement: Lancement GPUI par défaut
Le système SHALL lancer l'interface graphique GPUI par défaut lors de l'exécution de `rpa-gui`.

#### Scenario: Lancement sans flag
- **WHEN** l'utilisateur exécute `rpa-gui` sans argument
- **THEN** l'application affiche l'interface graphique GPUI

#### Scenario: Lancement avec flag --tui
- **WHEN** l'utilisateur exécute `rpa-gui --tui`
- **THEN** l'application affiche l'interface TUI ratatui existante

### Requirement: Panels dockables
Le système SHALL permettre à l'utilisateur d'ouvrir plusieurs panels (Tableau de bord, Journal, Saisie, etc.) simultanément dans des zones dockables de la fenêtre.

#### Scenario: Ouverture de plusieurs panels
- **WHEN** l'utilisateur clique sur "Journal" dans le menu ou la barre latérale
- **THEN** un panel Journal s'ouvre dans une zone dockable à côté du panel Tableau de bord

#### Scenario: Redimensionnement d'un panel
- **WHEN** l'utilisateur fait glisser la bordure entre deux panels
- **THEN** les panels se redimensionnent en conséquence

### Requirement: Layout customizable
Le système SHALL permettre à l'utilisateur de sauvegarder et restaurer sa configuration de layout (position et taille des panels).

#### Scenario: Sauvegarde du layout
- **WHEN** l'utilisateurconfigure un layout et clique sur "Sauvegarder la disposition"
- **THEN** le système enregistre la position et taille de tous les panels

#### Scenario: Restauration du layout
- **WHEN** l'utilisateur clique sur "Restaurer la disposition" au prochain lancement
- **THEN** le système recharge le layout sauvegardé

### Requirement: Fenêtres séparées
Le système SHALL permettre d'ouvrir certains écrans (Journal, Budget, Graphiques) dans des fenêtres séparées plutôt que dans des panels.

#### Scenario: Ouverture en fenêtre séparée
- **WHEN** l'utilisateur fait un clic droit sur "Journal" et choisit "Ouvrir dans une nouvelle fenêtre"
- **THEN** le système ouvre le Journal dans une nouvelle fenêtre native

### Requirement: Navigation souris native
Le système SHALL supporter la navigation à la souris native (clics, glisser-déposer, molette) sans nécessiter de raccourcis clavier.

#### Scenario: Clic sur un onglet
- **WHEN** l'utilisateur clique sur l'onglet "Budget" dans la barre de navigation
- **THEN** le panel Budget s'active ou s'ouvre

#### Scenario: Glisser-déposer
- **WHEN** l'utilisateur fait glisser un panel par sa barre de titre
- **THEN** le panel se détache et peut être réorganisé

### Requirement: Coexistence TUI/GUI
Le système SHALL conserver le TUI ratatui accessible via le flag `--tui` pendant une période de transition.

#### Scenario: Accès au TUI
- **WHEN** l'utilisateur exécute `rpa-gui --tui`
- **THEN** l'application affiche l'interface TUI complète avec tous les écrans fonctionnels

#### Scenario: Binaire rpa-tui
- **WHEN** l'utilisateur exécute `rpa-tui`
- **THEN** le système lance `rpa-gui --tui` (alias de compatibilité)
