# Spec Delta: saisir-transaction

## MODIFIED Requirements

### Requirement: Mode édition
Le système SHALL pré-remplir le brouillon depuis une ligne du journal, les postings élidés revenant
avec un montant vide, et enregistrer par remplacement de la transaction d'origine. Le formulaire
s'affiche en overlay dans l'onglet Journal, pas dans un onglet dédié.

#### Scenario: Enregistrer en édition
- **WHEN** l'utilisateur enregistre un brouillon issu du journal
- **THEN** une commande de modification est envoyée, jamais une suppression

#### Scenario: Ouverture en édition depuis le Journal
- **WHEN** l'utilisateur presse Entrée sur une ligne du Journal
- **THEN** l'overlay de saisie s'ouvre pré-rempli avec cette transaction

### Requirement: Ligne d'équilibrage explicite
Le système SHALL écrire explicitement la contrepartie de la ligne laissée vide avec son montant calculé
(pas de posting élidé), et MUST NOT écrire un posting à 0.00 lorsque le résidu est nul. La deuxième
ligne de posting est pré-remplie avec le compte d'équilibrage par défaut depuis la configuration.

#### Scenario: Une ligne vide
- **WHEN** une ligne est laissée sans montant
- **THEN** elle reçoit l'opposé du résidu de la devise concernée

#### Scenario: Pré-remplissage du compte d'équilibrage
- **WHEN** l'utilisateur ouvre un nouveau brouillon
- **THEN** la deuxième ligne de posting a le compte d'équilibrage par défaut pré-rempli
