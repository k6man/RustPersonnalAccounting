# Delta — saisir-transaction

## MODIFIED Requirements

### Requirement: Montants et devises
Le système SHALL parser les montants en `Decimal` et n'accepter que l'euro : un montant sans devise
vaut EUR, et toute devise autre que `EUR` MUST être refusée par un message qui la nomme.

#### Scenario: Montant sans devise
- **WHEN** l'utilisateur saisit `12.50`
- **THEN** la devise est EUR

#### Scenario: Devise non gérée refusée
- **WHEN** l'utilisateur saisit `10 USD`
- **THEN** le brouillon est refusé avec un motif qui nomme la devise, et rien n'est écrit

### Requirement: Fidélité de l'édition
Le système SHALL conserver, lors de l'édition d'une transaction depuis le journal, la devise de
chaque posting ainsi que son prix `@`, son coût `{}`, ses métadonnées et ses commentaires ; une
transaction dont un posting porte une devise autre que `EUR` MUST être refusée à l'édition avec un
motif qui la nomme, et un enregistrement sans modification MUST laisser le fichier identique octet
pour octet.

#### Scenario: Édition d'une transaction en devise
- **WHEN** l'utilisateur ouvre depuis le journal une transaction contenant `90 USD` puis l'enregistre
- **THEN** l'édition est refusée avec un motif qui nomme la devise, et le ledger reste inchangé

#### Scenario: Prix et coût conservés
- **WHEN** un posting porte un prix `@` ou un coût `{}`
- **THEN** l'enregistrement sans modification les réécrit à l'identique

#### Scenario: Métadonnées et commentaires conservés
- **WHEN** un posting porte une métadonnée (`idon: "2026-0001"`) ou un commentaire
- **THEN** l'enregistrement sans modification réécrit le posting avec cette métadonnée et ce commentaire

#### Scenario: Ligne modifiée sans héritage
- **WHEN** l'utilisateur change le compte ou le montant d'un posting annoté
- **THEN** le posting réécrit ne reprend ni le prix, ni le coût, ni les métadonnées, ni les commentaires d'origine
