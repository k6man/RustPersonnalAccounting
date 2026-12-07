# Delta — saisir-transaction

## MODIFIED Requirements

### Requirement: Fidélité de l'édition
Le système SHALL conserver, lors de l'édition d'une transaction depuis le journal, la devise de
chaque posting ainsi que son prix `@`, son coût `{}`, ses métadonnées et ses commentaires ; un
enregistrement sans modification MUST laisser le fichier identique octet pour octet.

#### Scenario: Édition d'une transaction en devise
- **WHEN** l'utilisateur ouvre une transaction contenant `90 USD` puis l'enregistre
- **THEN** la transaction réécrite porte toujours `90 USD`, jamais `90.00 EUR`

#### Scenario: Prix et coût conservés
- **WHEN** un posting porte un prix `@` ou un coût `{}`
- **THEN** l'enregistrement sans modification les réécrit à l'identique

#### Scenario: Métadonnées et commentaires conservés
- **WHEN** un posting porte une métadonnée (`idon: "2026-0001"`) ou un commentaire
- **THEN** l'enregistrement sans modification réécrit le posting avec cette métadonnée et ce commentaire

#### Scenario: Ligne modifiée sans héritage
- **WHEN** l'utilisateur change le compte ou le montant d'un posting annoté
- **THEN** le posting réécrit ne reprend ni le prix, ni le coût, ni les métadonnées, ni les commentaires d'origine
