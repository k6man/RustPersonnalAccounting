# Proposal

## Why

L'écran Import choisit son relevé via `rfd`, une **fenêtre native** : elle sort de la TUI,
n'est pas pilotable au clavier de façon homogène et bloque la boucle d'événements pendant
l'ouverture. Le reste de l'application est une TUI ratatui plein écran ; le choix du fichier
devrait rester dans le terminal.

## What Changes

- L'écran Import ouvre un **explorateur de fichiers intégré** (`ratatui-explorer`) en
  superposition, à la place de la fenêtre native, pour choisir le relevé CSV/OFX.
- Navigation au clavier du crate (↓/↑, ←/→, `j`/`k`/`h`/`l`) ; **Entrée** choisit le fichier
  sélectionné ou descend dans un dossier ; **Échap** referme l'explorateur sans rien choisir.
- L'explorateur s'ouvre sur le dossier du dernier fichier choisi, à défaut sur le dossier
  personnel, et affiche le dossier courant dans son cadre.
- La saisie manuelle du chemin (Entrée sans fichier) reste disponible et déclenche directement
  l'import ; `rfd` reste utilisé pour choisir le `main.beancount` (écran Git / panneau Ledger).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `importer-releve` : nouveau requirement « Choix du fichier à importer » (explorateur intégré,
  sélection, entrée dans un dossier, annulation) — la sélection du relevé n'était couverte par
  aucun scénario.

## Impact

- **Crates touchées** : `household-gui` (`views::import`, `app`), dépendance
  `ratatui-explorer =0.1.1` (dernière version compatible ratatui 0.26 — les 0.1.2+ exigent
  ratatui 0.28+), tests `gui_tui.rs`.
- **Format ledger** : aucun changement.
- **Raccourcis** : `f` ouvre l'explorateur (au lieu du sélecteur natif) ; Entrée sur un chemin
  saisi importe directement, sans passer par une fenêtre native.
