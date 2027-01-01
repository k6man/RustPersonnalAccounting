# Spec Delta: naviguer-application

## MODIFIED Requirements

### Requirement: Routage clavier par priorité
Le système SHALL router les touches dans l'ordre : modale de confirmation, overlay d'aide,
Ctrl+1..9/F1..F9, écran actif, commandes globales. `q` et Ctrl+C priment sur l'écran sauf saisie
de texte active ; pour `r`, `l` et `n`, une commande locale de l'écran prime sur la globale. Les
champs texte de la Saisie, le champ message de Git et les éditeurs consomment toutes les touches
lorsqu'ils ont le focus, lettres comprises. La touche `?` ouvre l'overlay d'aide contextuelle
lorsqu'aucun champ texte n'a le focus.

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
