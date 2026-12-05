# Spec Delta

## ADDED Requirements

### Requirement: Version du binaire

Le système SHALL fournir `rpa --version`, qui affiche sur la sortie standard le nom du binaire et la
version du workspace (`rpa <version>`) puis sort en 0, sans charger ni résoudre aucun ledger : la
version MUST être disponible même sans ledger accessible. `--version` MUST être reconnue comme
premier argument, avant la répartition des sous-commandes. Tout argument supplémentaire MUST être un
usage invalide (code 2, usage affiché).

#### Scenario: Version affichée

- **WHEN** `rpa --version` est lancé
- **THEN** la sortie standard contient `rpa` suivi de la version du workspace et le code de sortie est 0

#### Scenario: Aucun ledger requis

- **WHEN** `rpa --version` est lancé alors que le ledger résolu est introuvable
- **THEN** la version est affichée et le code de sortie est 0

#### Scenario: Argument en trop

- **WHEN** `rpa --version` est suivi d'un autre argument
- **THEN** la commande sort en 2 et affiche l'usage
