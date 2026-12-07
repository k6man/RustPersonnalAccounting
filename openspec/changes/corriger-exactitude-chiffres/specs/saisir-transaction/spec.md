# Spec Delta

## ADDED Requirements

### Requirement: Fidélité de l'édition
Le système SHALL conserver, lors de l'édition d'une transaction depuis le journal, la devise de
chaque posting ainsi que son prix `@` et son coût `{}` ; un enregistrement sans modification MUST
laisser le fichier identique octet pour octet.

#### Scenario: Édition d'une transaction en devise
- **WHEN** l'utilisateur ouvre une transaction contenant `90 USD` puis l'enregistre
- **THEN** la transaction réécrite porte toujours `90 USD`, jamais `90.00 EUR`

#### Scenario: Prix et coût conservés
- **WHEN** un posting porte un prix `@` ou un coût `{}`
- **THEN** l'enregistrement sans modification les réécrit à l'identique
