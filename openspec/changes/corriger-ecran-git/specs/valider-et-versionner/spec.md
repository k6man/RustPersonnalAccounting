# Spec Delta

## MODIFIED Requirements

### Requirement: Statut par fichier

Le système SHALL lister les fichiers modifiés avec leurs états (nouveau, modifié, supprimé, renommé,
en conflit, changement de type), index et arborescence pouvant se cumuler, et les chemins relatifs à
la racine du dépôt. Un fichier en conflit de fusion MUST rester visible avec un état dédié et MUST
empêcher le commit tant qu'il n'est pas résolu ; un changement de type MUST être signalé comme une
modification.

#### Scenario: Fichier modifié et indexé

- **WHEN** un fichier est modifié puis indexé
- **THEN** ses états sont cumulés dans une seule entrée

#### Scenario: Fichier en conflit

- **WHEN** un fichier est en conflit de fusion
- **THEN** il apparaît dans le statut avec un état de conflit et le commit est refusé avec un motif explicite

#### Scenario: Changement de type

- **WHEN** un fichier est remplacé par un répertoire (ou l'inverse)
- **THEN** il apparaît comme modifié au lieu de disparaître du statut

### Requirement: Commit validé

Le système SHALL, avant de commiter, recharger le ledger complet et refuser le commit s'il contient
une erreur fatale (les avertissements seuls ne bloquent pas), car libgit2 n'exécute pas le hook
pre-commit. Il SHALL indexer tout puis commiter. La validation, l'indexation et le commit MUST
s'exécuter sous le même verrou d'écriture que les writers du ledger, pour qu'aucune écriture
concurrente ne soit indexée sans validation.

#### Scenario: Ledger invalide

- **WHEN** l'utilisateur commite alors que le ledger a une erreur fatale
- **THEN** le commit est refusé et une erreur est affichée

#### Scenario: Identité absente

- **WHEN** `user.name` ou `user.email` ne sont pas configurés
- **THEN** l'identité de repli « Comptabilité du foyer » / `ledger@local` est utilisée

#### Scenario: Conflit non résolu

- **WHEN** l'utilisateur tente de commiter alors que l'index contient un fichier en conflit
- **THEN** le commit est refusé avec un motif explicite et aucun commit n'est créé

#### Scenario: Avertissements seuls

- **WHEN** le ledger ne contient que des avertissements de validation
- **THEN** le commit est autorisé

### Requirement: Message suggéré

Le système SHALL suggérer `ledger: AAAA-MM — saisie/édition (N fichier(s))` d'après le mois des
fichiers `transactions/AAAA/MM.beancount` modifiés, une plage `AAAA-MM → AAAA-MM` si plusieurs mois,
un message « budgets » pour `budgets/`, et un message générique sinon. L'extraction MUST être robuste
aux noms non ASCII et le pluriel MUST être correct. Le message reste éditable : aucun commit
silencieux.

#### Scenario: Un seul mois

- **WHEN** seul `transactions/2026/04.beancount` est modifié
- **THEN** le message suggéré contient `2026-04`

#### Scenario: Plusieurs mois

- **WHEN** plusieurs mois sont modifiés
- **THEN** le message indique la plage du premier au dernier mois

#### Scenario: Nom de fichier non ASCII

- **WHEN** un fichier de `transactions/AAAA/` porte un nom non ASCII
- **THEN** la suggestion est produite sans panique

#### Scenario: Un seul fichier hors transactions

- **WHEN** seul `budgets/2026.beancount` est modifié
- **THEN** le message est `ledger: budgets — édition (1 fichier)` au singulier

### Requirement: Historique et résumé de diff

Le système SHALL fournir l'historique (du plus récent) filtrable par les chemins du ledger résolu
(`main.beancount`, `transactions/`, `budgets/`), sans chemin codé en dur, et un résumé du diff
(fichiers, insertions, suppressions) qui compte le contenu des fichiers non suivis. Un dépôt sans
aucun commit MUST produire un historique vide et un écran informatif, jamais une erreur.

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
