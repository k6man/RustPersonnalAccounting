# valider-et-versionner Specification (delta)

## MODIFIED Requirements

### Requirement: Version du binaire

Le système SHALL fournir `--version` sur les binaires `rpa` et `rpa-tui`, affichant le
nom du binaire et la version du workspace puis sortant en 0, sans ledger ni terminal.

#### Scenario: Version affichée

- **WHEN** `rpa --version` est lancé
- **THEN** la sortie standard contient `rpa` suivi de la version du workspace et le code de sortie est 0

#### Scenario: Version de rpa-tui affichée

- **WHEN** `rpa-tui --version` est lancé
- **THEN** la sortie standard contient `rpa-tui` suivi de la version du workspace et le code de sortie est 0

#### Scenario: Aucun ledger requis

- **WHEN** `rpa --version` est lancé alors que le ledger résolu est introuvable
- **THEN** la version est affichée et le code de sortie est 0

#### Scenario: Aucun terminal requis

- **WHEN** `rpa-tui --version` est lancé
- **THEN** la version est affichée sans initialiser le terminal et le code de sortie est 0

#### Scenario: Argument en trop

- **WHEN** `rpa --version` est suivi d'un autre argument
- **THEN** la commande sort en 2 et affiche l'usage

#### Scenario: Argument en trop pour rpa-tui

- **WHEN** `rpa-tui --version` est suivi d'un autre argument
- **THEN** la commande sort en 2 et affiche un message d'erreur
