# regler-application Specification

## Purpose
Conserver les préférences de l'application localement, hors du ledger.

## Requirements

### Requirement: Contenu limité aux réglages
Le système SHALL stocker uniquement des réglages applicatifs (chemin du vrai ledger, rollover par
famille, profil d'import par défaut) et MUST NOT écrire de préférences dans le ledger.

#### Scenario: Bascule du rollover
- **WHEN** l'utilisateur active le rollover pour une famille
- **THEN** le réglage est persisté dans le TOML local

#### Scenario: Profil d'import par défaut
- **WHEN** `profil_import_defaut` est présent dans le TOML local
- **THEN** il est relu et l'écran Import l'utilise comme profil sélectionné au démarrage

### Requirement: Écriture atomique et démarrage tolérant

Le système SHALL écrire via temporaire caché, `sync_all` puis rename ; un TOML corrompu produit un
diagnostic et les valeurs par défaut, et l'application démarre toujours. Un fichier illisible MUST
NOT être réécrit tant qu'il n'a pas été corrigé ou supprimé explicitement, et le diagnostic MUST
rester consultable.

#### Scenario: TOML corrompu

- **WHEN** le fichier de préférences est illisible
- **THEN** un diagnostic est émis et les valeurs par défaut s'appliquent

#### Scenario: TOML corrompu non écrasé

- **WHEN** une sauvegarde est demandée alors que le fichier chargé était illisible
- **THEN** la sauvegarde est refusée avec un message citant le chemin, et le contenu du fichier reste identique
