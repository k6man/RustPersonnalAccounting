# Delta — importer-releve

## MODIFIED Requirements

### Requirement: Import de relevé

Le système SHALL transformer un relevé CSV ou OFX en brouillons de transactions proposés à
l'utilisateur, sans rien écrire avant validation explicite ; chaque brouillon MUST pouvoir être
accepté, corrigé (libellé et contrepartie) ou ignoré. Un posting sans montant MUST être conservé
comme posting de contrepartie, et une en-tête portant un tiers et un libellé MUST restituer les deux
champs sans les guillemets qui les délimitent, un guillemet du relevé étant conservé.

#### Scenario: Relevé valide

- **WHEN** l'utilisateur importe un relevé
- **THEN** chaque ligne devient un brouillon à accepter, corriger ou ignorer

#### Scenario: Correction du compte de contrepartie

- **WHEN** l'utilisateur corrige le compte de contrepartie d'un brouillon puis confirme l'écriture
- **THEN** la transaction écrite porte le compte saisi et la ligne non corrigée conserve le compte proposé par le profil

#### Scenario: Posting élidé de la contrepartie

- **WHEN** l'extraction produit une transaction dont le second posting n'a pas de montant
- **THEN** le brouillon conserve ce posting comme contrepartie, l'affiche dans la colonne « Contrepartie » et reste équilibré pour l'écriture

#### Scenario: Tiers et libellé séparés

- **WHEN** l'extraction produit une en-tête avec une chaîne de tiers puis une chaîne de libellé
- **THEN** le tiers et le libellé du brouillon correspondent aux deux chaînes, sans guillemets résiduels

#### Scenario: Guillemet dans le nom du marchand

- **WHEN** l'extraction produit une en-tête dont le nom de marchand contient un guillemet, échappé par le moteur d'extraction
- **THEN** le tiers et le libellé du brouillon portent ce guillemet sans barre oblique résiduelle, un `^` présent dans le libellé reste du texte, et le lien `^ofx-…` qui suit les chaînes reste un lien
