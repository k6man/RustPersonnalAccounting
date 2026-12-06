# Spec Delta

## MODIFIED Requirements

### Requirement: Commit validé

Le système SHALL, avant de commiter, recharger le ledger complet et refuser le commit s'il contient
une erreur fatale (les avertissements seuls ne bloquent pas), car libgit2 n'exécute pas le hook
pre-commit. Il SHALL indexer tout puis commiter. La validation, l'indexation et le commit MUST
s'exécuter sous le même verrou d'écriture que les writers du ledger, pour qu'aucune écriture
concurrente ne soit indexée sans validation.

#### Scenario: Ledger invalide

- **WHEN** l'utilisateur commite alors que le ledger a une erreur fatale
- **THEN** le commit est refusé et une erreur est affichée

#### Scenario: Ledger chargé mais invalide

- **WHEN** le ledger se charge sans erreur de chargement mais contient une erreur fatale de validation (par exemple une assertion de solde fausse)
- **THEN** le commit est refusé, le motif cite le code de l'erreur et aucun commit n'est créé

#### Scenario: Identité absente

- **WHEN** `user.name` ou `user.email` ne sont pas configurés
- **THEN** l'identité de repli « Comptabilité du foyer » / `ledger@local` est utilisée

#### Scenario: Conflit non résolu

- **WHEN** l'utilisateur tente de commiter alors que l'index contient un fichier en conflit
- **THEN** le commit est refusé avec un motif explicite et aucun commit n'est créé

#### Scenario: Avertissements seuls

- **WHEN** le ledger ne contient que des avertissements de validation
- **THEN** le commit est autorisé
