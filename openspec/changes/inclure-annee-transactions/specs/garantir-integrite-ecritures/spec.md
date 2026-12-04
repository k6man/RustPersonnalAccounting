# Spec Delta

## MODIFIED Requirements

### Requirement: Écriture canonique et chirurgicale
Le système SHALL produire les blocs via le formateur rustledger et modifier uniquement la span exacte
concernée, en préservant commentaires et mise en forme du reste du fichier ; si l'année du fichier
mensuel cible n'est couverte par aucun include de `main.beancount`, l'include de l'année MUST être
ajouté par la même mutation atomique, pour que l'écriture soit lue et validée au rechargement.

#### Scenario: Ajout d'une transaction
- **WHEN** une transaction datée du 2026-03-26 est ajoutée
- **THEN** elle est insérée dans `transactions/2026/03.beancount`, avant la première ligne de date strictement supérieure

#### Scenario: Fichier mensuel inexistant
- **WHEN** le fichier mensuel cible n'existe pas et que son année est déjà couverte par un include
- **THEN** il est créé avec un en-tête et `main.beancount` n'est pas modifié

#### Scenario: Année non incluse
- **WHEN** une transaction est écrite dans une année que les globs de `main.beancount` ne couvrent pas
- **THEN** `include "transactions/AAAA/*.beancount"` est ajouté à `main.beancount`, trié parmi les includes d'années de transactions, une seule fois, dans la même mutation atomique que le fichier mensuel
- **AND** la transaction écrite figure dans le snapshot rechargé
