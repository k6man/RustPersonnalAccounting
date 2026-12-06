# Spec Delta

## MODIFIED Requirements

### Requirement: Chargement complet et immuable
Le système SHALL charger includes, plugins, booking STRICT et validation, et produire un `Snapshot`
immuable ; toute écriture produit un nouveau `Snapshot`.

#### Scenario: Ledger avec erreur de validation
- **WHEN** le ledger contient une erreur de solde mais reste parsable
- **THEN** le chargement réussit, les erreurs restent consultables et `is_valid()` est faux

#### Scenario: Include manquant
- **WHEN** un fichier inclus est introuvable
- **THEN** le chargement aboutit quand même : le `Snapshot` est produit avec l'erreur `E0001`,
  `is_valid()` est faux, l'erreur est remontée à l'utilisateur (bannière) et `rpa check` sort en 1
- **AND** il ne s'agit pas d'un échec fatal de chargement (`CoreError`)

### Requirement: Directives sourcées
Le système SHALL conserver pour chaque directive son fichier et sa ligne (1-based), pour permettre
l'édition chirurgicale fichier + ligne.

#### Scenario: Directive synthétisée
- **WHEN** une directive n'a pas de source (ex. transaction de pad)
- **THEN** la demande de localisation retourne une erreur explicite
