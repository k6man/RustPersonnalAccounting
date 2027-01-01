# Spec Delta: afficher-aide-raccourcis

## Purpose

Fournit à l'utilisateur une liste complète et contextuelle des raccourcis clavier disponibles
dans l'onglet actif, accessible à tout moment via la touche `?`.

## ADDED Requirements

### Requirement: Overlay d'aide contextuelle
Le système SHALL afficher, sur appui de la touche `?`, une overlay modale listant tous les
raccourcis clavier de l'onglet actif, groupés par catégorie (Navigation, Actions, Filtres,
Global). L'overlay MUST se fermer sur `?` ou `Esc`.

#### Scenario: Ouverture de l'aide
- **WHEN** l'utilisateur presse `?` sur n'importe quel onglet
- **THEN** une overlay modale affiche les raccourcis de l'onglet courant

#### Scenario: Fermeture par ?
- **WHEN** l'overlay d'aide est affichée et que l'utilisateur presse `?`
- **THEN** l'overlay se ferme et l'onglet redevient actif

#### Scenario: Fermeture par Esc
- **WHEN** l'overlay d'aide est affichée et que l'utilisateur presse `Esc`
- **THEN** l'overlay se ferme sans retour au tableau de bord

#### Scenario: Contenu contextuel
- **WHEN** l'utilisateur ouvre l'aide sur l'onglet Journal
- **THEN** la liste affiche les raccourcis spécifiques au Journal (Entrée, Suppr, n, /, r)
- **AND** les raccourcis globaux (Esc, q, ?, Ctrl+1..9)

#### Scenario: Contenu contextuel Budget
- **WHEN** l'utilisateur ouvre l'aide sur l'onglet Budget
- **THEN** la liste affiche les raccourcis spécifiques au Budget (e, c, g, [, ])
- **AND** les raccourcis globaux
