# saisir-transaction Specification

## Purpose
Enregistrer ou corriger une dépense, un revenu ou un transfert avec une aide à la saisie et un avis immédiat sur la validité du brouillon.

## Requirements

### Requirement: Validation de forme
Le système SHALL signaler : date invalide (attendu AAAA-MM-JJ), libellé vide, flag différent de `*` ou
`!`, compte manquant sur une ligne avec montant, montant illisible, absence de posting, plus d'une ligne
d'équilibrage, déséquilibre par devise, et devises mélangées avec équilibrage automatique. Un brouillon
dont toutes les lignes renseignées ont un compte mais aucun montant MUST être refusé comme absence de
posting, même si une ligne d'équilibrage est laissée vide.

#### Scenario: Brouillon déséquilibré
- **WHEN** les montants ne s'annulent pas et aucune ligne n'est laissée vide
- **THEN** une erreur « déséquilibre » indique le reste par devise

#### Scenario: Ligne entièrement vide
- **WHEN** une ligne n'a ni compte ni montant
- **THEN** elle est ignorée

#### Scenario: Aucun montant saisi
- **WHEN** toutes les lignes renseignées portent un compte et laissent le montant vide
- **THEN** le brouillon est refusé (« au moins un montant ») et aucune transaction sans posting ne peut être enregistrée

### Requirement: Ligne d'équilibrage explicite
Le système SHALL écrire explicitement la contrepartie de la ligne laissée vide avec son montant calculé
(pas de posting élidé), et MUST NOT écrire un posting à 0.00 lorsque le résidu est nul.

#### Scenario: Une ligne vide
- **WHEN** une ligne est laissée sans montant
- **THEN** elle reçoit l'opposé du résidu de la devise concernée

### Requirement: Montants et devises
Le système SHALL parser les montants en `Decimal`, avec EUR par défaut et la saisie « 10 USD » possible.

#### Scenario: Montant sans devise
- **WHEN** l'utilisateur saisit `12.50`
- **THEN** la devise est EUR

### Requirement: Tags et liens
Le système SHALL extraire les tags depuis les symboles `#` et les liens depuis `^`.

#### Scenario: Saisie de tags
- **WHEN** le champ tags contient `#vacances #2026`
- **THEN** la transaction porte les tags `vacances` et `2026`

### Requirement: Autocomplétion
Le système SHALL proposer les comptes ouverts à la date saisie et les tiers triés par fréquence.

#### Scenario: Compte fermé
- **WHEN** un compte est fermé à la date saisie
- **THEN** il n'est pas proposé

### Requirement: Mode édition
Le système SHALL pré-remplir le brouillon depuis une ligne du journal, les postings élidés revenant
avec un montant vide, et enregistrer par remplacement de la transaction d'origine.

#### Scenario: Enregistrer en édition
- **WHEN** l'utilisateur enregistre un brouillon issu du journal
- **THEN** une commande de modification est envoyée, jamais une suppression

### Requirement: Refus conservant le brouillon
Le système SHALL conserver le brouillon lorsque l'écriture est refusée et afficher le motif.

#### Scenario: Compte fermé refusé par le writer
- **WHEN** la pré-vérification refuse l'écriture
- **THEN** le ledger est inchangé et le brouillon reste éditable

### Requirement: Saisie au clavier dans les champs texte
Le système SHALL router les caractères imprimables vers le champ texte actif avant les raccourcis de
l'écran. Le curseur MUST se déplacer d'un caractère Unicode à la fois avec ← et → et MUST rester sur une
frontière de caractère. Un champ à largeur maximale MUST tronquer son affichage sur une frontière de
caractère et compter sa largeur en colonnes, jamais en octets.

#### Scenario: Plus dans le libellé
- **WHEN** l'utilisateur tape `+` dans le champ Libellé
- **THEN** le caractère est inséré dans le libellé et aucun posting n'est ajouté

#### Scenario: Flèche droite
- **WHEN** le curseur est au début de « Courses » et l'utilisateur presse →
- **THEN** le curseur avance d'un caractère et le texte reste intact

#### Scenario: Caractère accentué à la limite de largeur
- **WHEN** la valeur d'un champ à largeur maximale dépasse cette largeur et qu'un caractère accentué chevauche la limite
- **THEN** l'affichage est coupé proprement avant ce caractère, sans panique
