# Delta — importer-releve

## MODIFIED Requirements

### Requirement: Profils d'import cohérents avec le plan de comptes d'exemple
Le système SHALL fournir des profils d'import dont chaque compte cible, chaque compte de repli
effectif et chaque compte du dictionnaire marchand susceptible d'être produit sont ouverts dans le
ledger d'exemple, afin que l'import du bac à sable aboutisse.

#### Scenario: Profils livrés
- **WHEN** `examples/ledger/importers.toml` est chargé avec `examples/ledger/accounts.beancount`
- **THEN** chaque `account` cible des neuf profils, chaque `default_expense`/`default_income` et chaque compte du dictionnaire marchand activé figurent parmi les comptes ouverts
