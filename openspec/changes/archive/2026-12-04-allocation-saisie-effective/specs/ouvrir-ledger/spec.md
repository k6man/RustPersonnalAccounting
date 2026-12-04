# Spec Delta

## MODIFIED Requirements

### Requirement: Prise en charge du fichier allocations_epargnes.beancount
Le système SHALL reconnaître et charger le fichier `allocations_epargnes.beancount` inclus via `include "allocations_epargnes.beancount"` dans `main.beancount`, et exposer les directives `custom "allocation"` pour la capability `epargne-allocations` ; quand l'include est absent, le writer d'allocations l'ajoute à la première écriture (voir `garantir-integrite-ecritures`).

#### Scenario: Include allocations présent
- **WHEN** `main.beancount` contient `include "allocations_epargnes.beancount"` et ce fichier existe
- **THEN** le chargement réussit et les directives `custom "allocation"` sont disponibles dans le snapshot

#### Scenario: Include allocations absent
- **WHEN** `main.beancount` ne contient pas d'include `allocations_epargnes.beancount`
- **THEN** le chargement réussit sans erreur ; aucune directive allocation n'est exposée
- **AND** la première écriture d'allocation ajoute l'include, rendant l'enveloppe visible au rechargement

#### Scenario: Fichier allocations introuvable mais include déclaré
- **WHEN** l'include est présent dans `main.beancount` mais le fichier n'existe pas
- **THEN** le chargement aboutit mais le ledger est signalé invalide, l'erreur d'include introuvable étant remontée à l'utilisateur (bannière d'erreurs) ; aucune allocation n'est exposée
- **AND** le comportement est celui, standard, des includes de rustledger — pas un échec fatal du chargement
