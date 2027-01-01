# Spec Delta: regler-application

## ADDED Requirements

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
