# Delta — naviguer-application

## ADDED Requirements

### Requirement: q quitte depuis tout écran
Le système SHALL quitter l'application sur `q` depuis chaque écran, sauf lorsqu'une saisie de texte est active, où `q` est inséré. Ctrl+C quitte toujours.

#### Scenario: q depuis le Journal
- **WHEN** `q` est pressé sur le Journal hors édition de filtre
- **THEN** l'application se termine

#### Scenario: q dans un filtre du Journal
- **WHEN** `q` est pressé pendant l'édition d'un filtre du Journal
- **THEN** le caractère est inséré dans le filtre et l'application ne se termine pas

#### Scenario: q depuis l'Import
- **WHEN** `q` est pressé sur l'Import hors correction de libellé
- **THEN** l'application se termine

#### Scenario: q depuis Épargne
- **WHEN** `q` est pressé sur Épargne hors édition d'une enveloppe
- **THEN** l'application se termine

## MODIFIED Requirements

### Requirement: Routage clavier par priorité
Le système SHALL router les touches dans l'ordre : modale de confirmation, Ctrl+1..9/F1..F9, écran actif, commandes globales. `q` et Ctrl+C priment sur l'écran sauf saisie de texte active ; pour `r`, `l` et `n`, une commande locale de l'écran prime sur la globale. Les champs texte de la Saisie, le champ message de Git et les éditeurs consomment toutes les touches lorsqu'ils ont le focus, lettres comprises.

#### Scenario: Lettre tapée dans un champ
- **WHEN** l'utilisateur tape `q` dans un champ texte de la Saisie
- **THEN** le caractère est inséré et l'application ne quitte pas

#### Scenario: Commande locale prioritaire
- **WHEN** `r` puis `l` sont pressés sur le Journal hors édition de filtre
- **THEN** `r` réinitialise les filtres sans recharger le ledger, puis `l` ouvre le panneau Ledger

#### Scenario: Commande globale de repli
- **WHEN** `n` est pressé sur le Tableau de bord
- **THEN** l'écran Saisie s'ouvre avec un brouillon vierge
