# Spec Delta

## ADDED Requirements

### Requirement: Prise en charge du fichier allocations_epargnes.beancount
Le système SHALL reconnaître et charger le fichier `allocations_epargnes.beancount` inclus via `include "allocations_epargnes.beancount"` dans `main.beancount`, et exposer les directives `custom "allocation"` pour la capability `epargne-allocations`.

#### Scenario: Include allocations présent
- **WHEN** `main.beancount` contient `include "allocations_epargnes.beancount"` et ce fichier existe
- **THEN** le chargement réussit et les directives `custom "allocation"` sont disponibles dans le snapshot

#### Scenario: Include allocations absent
- **WHEN** `main.beancount` ne contient pas d'include `allocations_epargnes.beancount`
- **THEN** le chargement réussit sans erreur ; aucune directive allocation n'est exposée

#### Scenario: Fichier allocations introuvable mais include déclaré
- **WHEN** l'include est présent dans `main.beancount` mais le fichier n'existe pas
- **THEN** le chargement aboutit mais le ledger est signalé invalide, l'erreur d'include introuvable étant remontée à l'utilisateur (bannière d'erreurs) ; aucune allocation n'est exposée
- **AND** le comportement est celui, standard, des includes de rustledger — pas un échec fatal du chargement

### Requirement: Comptes Assets:Epargne:Bloque:* dans le plan de comptes
Le système SHALL exposer les comptes `Assets:Epargne:Bloque:*` (PEE, AssuranceVie, etc.) dans la liste des comptes ouverts, avec leurs devises et métadonnées, pour permettre le calcul de l'épargne bloquée.

#### Scenario: Comptes bloqués ouverts
- **WHEN** le ledger contient `open Assets:Epargne:Bloque:PEE` et `open Assets:Epargne:Bloque:AssuranceVie`
- **THEN** ces comptes apparaissent dans la liste des comptes avec préfixe `Assets:Epargne:Bloque:`