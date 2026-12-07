# Spec Delta

## MODIFIED Requirements

### Requirement: Détection des doublons
Le système SHALL signaler tout brouillon dont la date, le montant, la devise et le libellé
correspondent à une transaction existante du ledger.

#### Scenario: Réimport du même relevé
- **WHEN** un relevé déjà importé est réimporté
- **THEN** les lignes déjà présentes sont marquées comme doublons et décochées par défaut

#### Scenario: Deux achats identiques le même jour
- **WHEN** deux transactions du même jour partagent le compte et le montant mais pas le libellé
- **THEN** aucune des deux n'est marquée comme doublon

## ADDED Requirements

### Requirement: Profils d'import cohérents avec le plan de comptes d'exemple
Le système SHALL fournir des profils d'import dont chaque compte cible est ouvert dans le ledger
d'exemple, afin que l'import du bac à sable aboutisse.

#### Scenario: Profils livrés
- **WHEN** `examples/ledger/importers.toml` est chargé avec `examples/ledger/accounts.beancount`
- **THEN** chaque `account` cible des neuf profils figure parmi les comptes ouverts
