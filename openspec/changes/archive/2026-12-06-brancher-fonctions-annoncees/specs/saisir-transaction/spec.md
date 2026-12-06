# Spec Delta

## MODIFIED Requirements

### Requirement: Autocomplétion

Le système SHALL proposer, sous le champ actif, les comptes ouverts à la date du brouillon (sinon du
jour) et les tiers triés par fréquence puis alphabétiquement. ↑ et ↓ MUST parcourir les suggestions
sans quitter le champ ; Tab ou Entrée MUST insérer la suggestion sélectionnée à la place du champ et
fermer la liste ; Échap MUST fermer la liste sans annuler le brouillon ni changer d'écran. Sans
suggestion, Tab et Entrée gardent leur comportement habituel.

#### Scenario: Compte fermé

- **WHEN** un compte est fermé à la date saisie
- **THEN** il n'est pas proposé

#### Scenario: Tiers par fréquence

- **WHEN** le champ Tiers contient une saisie partielle
- **THEN** les tiers dont le libellé la contient sont proposés, les plus fréquents d'abord

#### Scenario: Insertion d'une suggestion

- **WHEN** une suggestion est sélectionnée et l'utilisateur presse Tab ou Entrée
- **THEN** elle remplace le contenu du champ, le curseur se place en fin et la liste se ferme

#### Scenario: Fermeture par Échap

- **WHEN** l'utilisateur presse Échap alors que la liste est ouverte
- **THEN** la liste se ferme, le brouillon reste identique et l'écran ne change pas

#### Scenario: Compte d'un posting à la date du brouillon

- **WHEN** l'utilisateur saisit un compte dans un posting
- **THEN** seuls les comptes ouverts à la date du brouillon sont proposés

#### Scenario: Navigation dans la liste

- **WHEN** la liste est ouverte et l'utilisateur presse ↑ ou ↓
- **THEN** la sélection parcourt les suggestions sans changer de champ actif
