# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
