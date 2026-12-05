# Spec Delta

## MODIFIED Requirements

### Requirement: Commande check

Le système SHALL fournir `household-cli check [<main.beancount>]` avec les codes de sortie 0 (aucune
erreur fatale), 1 (erreur fatale, y compris erreur de chargement) et 2 (usage). Les avertissements
MUST être affichés sans changer le code de sortie : seules les erreurs fatales rendent le ledger
invalide, comme pour `rledger check` et pour la pré-vérification du writer.

#### Scenario: Ledger valide

- **WHEN** `check` est lancé sur un ledger sans erreur
- **THEN** le code de sortie est 0

#### Scenario: Include manquant

- **WHEN** un include est absent
- **THEN** le code de sortie est 1

#### Scenario: Avertissements seuls

- **WHEN** le ledger ne contient que des avertissements (par exemple un compte fermé avec un solde résiduel)
- **THEN** les avertissements sont affichés et le code de sortie est 0

#### Scenario: Erreur fatale accompagnée d'avertissements

- **WHEN** le ledger contient au moins une erreur fatale et des avertissements
- **THEN** tous les diagnostics sont affichés et le code de sortie est 1

### Requirement: Commande balances

Le système SHALL fournir `household-cli balances [<main>] [--date=AAAA-MM-JJ]` affichant les soldes
par compte et devise, à la date donnée (incluse) ou à la fin du ledger. Le chemin positionnel
optionnel et l'option `--date` MUST être reconnus quel que soit leur ordre ; une option inconnue ou
une date invalide MUST produire le code d'usage 2.

#### Scenario: Date invalide

- **WHEN** `--date` n'est pas une date valide
- **THEN** la commande échoue avec le code d'usage

#### Scenario: Date seule

- **WHEN** `balances --date=2026-01-01` est lancé sans chemin
- **THEN** le ledger est résolu par la chaîne habituelle et les soldes sont calculés à cette date

#### Scenario: Chemin puis date

- **WHEN** `balances <main.beancount> --date=2026-01-01` est lancé
- **THEN** les soldes du ledger donné sont calculés à cette date, comme pour l'ordre inverse

### Requirement: Hook pre-commit

Le système SHALL fournir un hook `githooks/pre-commit` qui valide le ledger du dépôt courant
(`main.beancount` à la racine, ou `examples/ledger/main.beancount` dans le dépôt logiciel), via
`rledger` ou en repli `household-cli`, et refuse le commit en cas d'erreur fatale. Les avertissements
seuls MUST NOT bloquer le commit.

#### Scenario: Commit invalide

- **WHEN** un commit contient un ledger avec une erreur fatale
- **THEN** le commit est refusé

#### Scenario: Hook partagé avec le dépôt du vrai ledger

- **WHEN** `just setup-ledger <dossier>` est exécuté
- **THEN** `core.hooksPath` du dépôt du ledger pointe vers `githooks/` du dépôt logiciel (chemin absolu)

#### Scenario: Avertissements seuls

- **WHEN** le ledger du commit ne contient que des avertissements de validation
- **THEN** le repli `household-cli` sort en 0 et le commit est autorisé
