# Delta — importer-releve

## ADDED Requirements

### Requirement: Liens du relevé conservés

Le système SHALL conserver les liens portés par l'en-tête d'une transaction extraite (`^ofx-…`,
identifiant FITID du relevé OFX) dans le brouillon puis dans la transaction écrite ; un lien MUST
NOT être absorbé par le tiers ni par le libellé.

#### Scenario: Lien OFX conservé à l'écriture

- **WHEN** l'extraction produit une transaction portant un lien `^ofx-…`
- **THEN** le brouillon porte ce lien, le libellé reste inchangé et la transaction écrite dans le ledger conserve le lien
