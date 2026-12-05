# Spec Delta

## MODIFIED Requirements

### Requirement: Commande balances

Le système SHALL fournir `household-cli balances [<main>] [--date AAAA-MM-JJ]` affichant les soldes
par compte et devise à la date donnée (incluse), ou à la fin du ledger. La valeur de `--date` MUST
être l'argument suivant ; la forme collée `--date=…` MUST être refusée en code d'usage 2 avec un
message qui rappelle la forme attendue. Chemin et `--date` MUST être acceptés dans n'importe quel
ordre, et tout usage fautif MUST sortir en 2.

#### Scenario: Date invalide

- **WHEN** `--date` n'est pas une date valide
- **THEN** la commande échoue avec le code d'usage

#### Scenario: Date seule

- **WHEN** `balances --date 2026-01-01` est lancé sans chemin
- **THEN** le ledger est résolu par la chaîne habituelle et les soldes sont calculés à cette date

#### Scenario: Chemin puis date

- **WHEN** `balances <main.beancount> --date 2026-01-01` est lancé
- **THEN** les soldes du ledger donné sont calculés à cette date, comme pour l'ordre inverse

#### Scenario: Forme collée refusée

- **WHEN** `balances --date=2026-01-01` est lancé
- **THEN** la commande échoue avec le code d'usage et le message donne la forme `--date AAAA-MM-JJ`

#### Scenario: Valeur manquante

- **WHEN** `--date` est le dernier argument, sans valeur
- **THEN** la commande échoue avec le code d'usage et un message qui attend une date
