# Spec Delta: naviguer-application

## MODIFIED Requirements

### Requirement: Écran unique à onglets
Le système SHALL proposer neuf écrans — Tableau de bord, Journal, Budget, Rapports,
Graphiques, Git, Import, Épargne / Allocations, Configuration — accessibles par Ctrl+1..9 ou F1..F9 et par clic sur
la barre du haut.

#### Scenario: Changement d'écran
- **WHEN** l'utilisateur presse F3
- **THEN** l'écran Budget devient actif

#### Scenario: Dernier écran
- **WHEN** l'utilisateur presse Ctrl+9 ou F9
- **THEN** l'écran Configuration devient actif

#### Scenario: Onglet Saisie supprimé
- **WHEN** l'utilisateur cherche à accéder à l'ancien onglet Saisie
- **THEN** la saisie de transaction est disponible via l'overlay dans l'onglet Journal (touche `n`)
