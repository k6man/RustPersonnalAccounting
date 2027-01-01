# Spec Delta

## MODIFIED Requirements

### Requirement: Écran unique à onglets
Le système SHALL proposer neuf écrans — Tableau de bord, Journal, Budget, Rapports,
Graphiques, Git, Import, Épargne / Allocations, Configuration — accessibles par F1..F9 et par clic sur
la barre du haut.

#### Scenario: Changement d'écran
- **WHEN** l'utilisateur presse F3
- **THEN** l'écran Budget devient actif

#### Scenario: Dernier écran
- **WHEN** l'utilisateur presse F9
- **THEN** l'écran Configuration devient actif

#### Scenario: Onglet Saisie supprimé
- **WHEN** l'utilisateur cherche à accéder à l'ancien onglet Saisie
- **THEN** la saisie de transaction est disponible via l'overlay dans l'onglet Journal (touche `n`)

### Requirement: Routage clavier par priorité
Le système SHALL router les touches dans l'ordre : modale de confirmation, overlay d'aide,
F1..F9, écran actif, commandes globales. `q` et Ctrl+C priment sauf saisie de texte
active. La touche `?` ouvre l'overlay d'aide contextuelle hors champ texte.

#### Scenario: Lettre tapée dans un champ
- **WHEN** l'utilisateur tape `q` dans un champ texte de la Saisie
- **THEN** le caractère est inséré et l'application ne quitte pas

#### Scenario: Aide contextuelle
- **WHEN** l'utilisateur presse `?` hors champ texte
- **THEN** l'overlay d'aide contextuelle s'ouvre

#### Scenario: Commande locale prioritaire
- **WHEN** `r` puis `l` sont pressés sur le Journal hors édition de filtre
- **THEN** `r` réinitialise les filtres sans recharger le ledger, puis `l` ouvre le panneau Ledger

#### Scenario: Commande globale de repli
- **WHEN** `n` est pressé sur le Tableau de bord
- **THEN** l'overlay de saisie s'ouvre avec un brouillon vierge

### Requirement: Barre d'aide permanente
Le système SHALL afficher en bas d'écran, hors flash, une barre d'aide citant les neuf écrans
(`F1..F9`), `Esc` pour revenir au tableau de bord et `q` pour quitter.

#### Scenario: Aide affichée
- **WHEN** aucun flash ni échec n'occupe la ligne de pied
- **THEN** la barre d'aide mentionne `F1..F9`
