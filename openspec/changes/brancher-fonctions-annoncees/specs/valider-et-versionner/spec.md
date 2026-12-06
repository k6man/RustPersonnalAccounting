# Spec Delta

## MODIFIED Requirements

### Requirement: Statut par fichier

Le système SHALL lister les fichiers modifiés avec leurs états (nouveau, modifié, supprimé, renommé,
en conflit, changement de type), index et arborescence cumulables, chemins relatifs à la racine. Un
renommage MUST apparaître comme une entrée unique avec son chemin d'origine. Un conflit MUST rester
visible et bloquer le commit tant qu'il n'est pas résolu ; un changement de type MUST être signalé
comme une modification.

#### Scenario: Fichier modifié et indexé

- **WHEN** un fichier est modifié puis indexé
- **THEN** ses états sont cumulés dans une seule entrée

#### Scenario: Fichier en conflit

- **WHEN** un fichier est en conflit de fusion
- **THEN** il apparaît dans le statut avec un état de conflit et le commit est refusé avec un motif explicite

#### Scenario: Changement de type

- **WHEN** un fichier est remplacé par un répertoire (ou l'inverse)
- **THEN** il apparaît comme modifié au lieu de disparaître du statut

#### Scenario: Renommage

- **WHEN** un fichier est renommé, que le renommage soit indexé ou non
- **THEN** une seule entrée « renommé » indique l'ancien et le nouveau chemin

#### Scenario: Statut affiché à l'écran

- **WHEN** l'écran Git est ouvert avec des fichiers modifiés
- **THEN** chaque fichier apparaît avec son état et son chemin relatif à la racine du dépôt

### Requirement: Historique et résumé de diff

Le système SHALL fournir l'historique (du plus récent) filtrable par les chemins du ledger résolu
(`main.beancount`, `transactions/`, `budgets/`), sans chemin codé en dur, et un résumé du diff
(fichiers, insertions, suppressions) qui compte le contenu des fichiers non suivis et compte un
renommage pour un seul fichier. Un dépôt sans aucun commit MUST produire un historique vide et un
écran informatif, jamais une erreur.

#### Scenario: Dépôt introuvable

- **WHEN** aucun dépôt git n'englobe le ledger
- **THEN** l'écran Git est informatif (`disponible = false`) sans erreur fatale

#### Scenario: Ledger à la racine du dépôt

- **WHEN** le ledger résolu est un dépôt git avec `main.beancount` et `transactions/` à sa racine
- **THEN** l'historique liste les commits qui touchent ces chemins

#### Scenario: Dépôt sans commit

- **WHEN** le dépôt du ledger ne contient encore aucun commit
- **THEN** l'historique est vide et l'écran Git reste disponible sans message d'erreur

#### Scenario: Nouveau fichier mensuel non suivi

- **WHEN** un fichier `transactions/AAAA/MM.beancount` non suivi est présent dans l'arborescence
- **THEN** le résumé du diff compte ses insertions

#### Scenario: Renommage compté une fois

- **WHEN** un fichier est renommé entre HEAD et l'arborescence
- **THEN** le résumé du diff le compte comme un seul fichier, pas comme une suppression et un ajout
