# Spec Delta

## MODIFIED Requirements

### Requirement: Écran unique à onglets
Le système SHALL proposer neuf écrans — Tableau de bord, Journal, Saisie, Budget, Rapports,
Graphiques, Git, Import, Épargne / Allocations — accessibles par Ctrl+1..9 ou F1..F9 et par clic sur
la barre du haut.

#### Scenario: Changement d'écran
- **WHEN** l'utilisateur presse F4
- **THEN** l'écran Budget devient actif

#### Scenario: Dernier écran
- **WHEN** l'utilisateur presse Ctrl+9 ou F9
- **THEN** l'écran Épargne / Allocations devient actif

### Requirement: Routage clavier par priorité
Le système SHALL router les touches dans l'ordre : modale de confirmation, Ctrl+1..9/F1..F9, écran
actif, commandes globales (q/r/l/Esc). Les écrans à champ texte (Saisie, Git) et les éditeurs
consomment toutes les touches, lettres comprises.

#### Scenario: Lettre tapée dans un champ
- **WHEN** l'utilisateur tape `q` dans un champ texte de la Saisie
- **THEN** le caractère est inséré et l'application ne quitte pas

## ADDED Requirements

### Requirement: Barre d'aide permanente
Le système SHALL afficher en bas d'écran, hors flash, une barre d'aide citant les neuf écrans
(`Ctrl+1..9` / `F1..F9`), `Esc` pour revenir au tableau de bord et `q` pour quitter.

#### Scenario: Aide affichée
- **WHEN** aucun flash ni échec n'occupe la ligne de pied
- **THEN** la barre d'aide mentionne `Ctrl+1..9` et `F1..F9`
