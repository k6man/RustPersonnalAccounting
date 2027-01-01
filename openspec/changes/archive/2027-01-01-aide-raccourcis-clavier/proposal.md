# Proposal: Système d'aide contextuelle des raccourcis clavier

## Why

Les raccourcis clavier de l'application sont nombreux et spécifiques à chaque onglet, mais peu
découvrables. Un système d'aide contextuelle (touche `?`) permet à l'utilisateur de découvrir
tous les raccourcis disponibles pour l'onglet courant sans consulter la documentation.

## What Changes

- **Nouvelle touche `?`** : affiche une overlay modale listant tous les raccourcis clavier de
  l'onglet actif
- **Aide contextuelle** : chaque onglet affiche ses propres raccourcis spécifiques, plus les
  raccourcis globaux (Esc, q, Ctrl+1..9, ?)
- **Overlay modale** : l'aide s'affiche par-dessus le contenu de l'onglet, fermeture par `?` ou `Esc`
- **Barre d'aide enrichie** : la barre du bas affiche `?` pour l'aide en plus des hints existants

## Capabilities

### New Capabilities

- `afficher-aide-raccourcis` : système d'aide contextuelle des raccourcis clavier par onglet

### Modified Capabilities

- `naviguer-application` : nouvelle requirement pour la touche `?` d'aide contextuelle

## Impact

- **Crates GUI** (`rpa-gui`) :
  - `app.rs` : gestion de l'état de l'overlay d'aide, routage de la touche `?`
  - Nouveau module `views/aide.rs` pour le rendu de l'overlay d'aide
  - Chaque vue d'onglet doit exposer sa liste de raccourcis
- **Specs OpenSpec** : 1 nouvelle capability, 1 capability modifiée
- **Tests** : tests TUI pour l'overlay d'aide sur chaque onglet
