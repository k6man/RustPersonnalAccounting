# Proposal: Filtres repliables et hints clavier dans le Journal

## Why

Le système de filtres du Journal prend 5 lignes verticales en permanence, ce qui réduit
l'espace pour le tableau des transactions. De plus, les boutons `[Modifier]` et `[Supprimer]`
prennent de la place dans la barre d'action alors que les raccourcis clavier existent déjà.

## What Changes

- **Filtres repliables** : la barre de filtres est repliée par défaut (1 ligne au lieu de 5),
  déployée avec la touche `/`, repliée avec `Esc` ou un clic extérieur
- **Badge "FILTRE ACTIF"** : les filtres actifs restent indiqués même quand la barre est repliée
- **Suppression des boutons** `[Modifier]` et `[Supprimer]` : remplacés par des hints clavier
  visibles ("Entrée: modif · Suppr: suppr")
- **Hints clavier en 2 lignes** : une ligne pour le résumé des transactions, une ligne pour
  les raccourcis disponibles

## Capabilities

### Modified Capabilities

- `parcourir-journal` : nouvelle requirement pour les filtres repliables et les hints clavier
  (suppression des boutons d'action)

## Impact

- **Crates GUI** (`rpa-gui`) :
  - `views/journal.rs` : refonte du rendu (filtres repliables, suppression des boutons,
    ajout des hints clavier)
  - `app.rs` : adaptation du routage clavier pour `/` (déploiement des filtres)
- **Specs OpenSpec** : 1 capability modifiée (parcourir-journal)
- **Tests** : mise à jour des tests TUI pour les filtres repliables
