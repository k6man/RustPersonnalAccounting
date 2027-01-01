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

### Requirement: Onglet Configuration
Le système SHALL proposer un onglet Configuration (9ème onglet, Ctrl+9/F9) permettant d'éditer les
préférences applicatives : chemin du ledger, compte d'équilibrage par défaut, profil d'import par
défaut, et rollover par famille. Le compte d'équilibrage par défaut MUST être validé (existe dans le
ledger et est ouvert à la date courante) avant sauvegarde.

#### Scenario: Ouverture de l'onglet Configuration
- **WHEN** l'utilisateur presse Ctrl+9 ou F9
- **THEN** l'onglet Configuration devient actif avec les champs de préférences affichés

#### Scenario: Modification du compte d'équilibrage
- **WHEN** l'utilisateur modifie le compte d'équilibrage par défaut
- **THEN** la valeur est validée (compte existant et ouvert) avant d'être sauvegardée

#### Scenario: Compte d'équilibrage invalide
- **WHEN** l'utilisateur saisit un compte inexistant ou fermé
- **THEN** la sauvegarde est refusée avec un message citant le motif

#### Scenario: Sauvegarde des préférences
- **WHEN** l'utilisateur actionne « Sauvegarder »
- **THEN** les préférences sont écrites dans le fichier TOML local de manière atomique
