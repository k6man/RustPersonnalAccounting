# Spec Delta

## REMOVED Requirements

### Requirement: Directives sourcées
**Reason**: Son unique scénario (`Directive synthétisée`) décrit une directive sans source produite
par le moteur, alors que le `Snapshot` n'expose que les entrées du parseur, toutes localisées. Aucun
test ne peut porter ce scénario sans fabriquer un cas qui n'existe pas.

**Migration**: Remplacé par `Localisation des directives`, qui conserve la promesse d'édition
chirurgicale et décrit l'erreur réellement atteignable : un index qui ne correspond plus à une
directive du `Snapshot`.

## ADDED Requirements

### Requirement: Localisation des directives
Le système SHALL conserver pour chaque directive son fichier et sa ligne (1-based), pour permettre
l'édition chirurgicale fichier + ligne. Toute directive exposée par le `Snapshot` provient du
parseur : aucune n'est synthétisée, donc chacune porte sa source.

#### Scenario: Index périmé après rechargement
- **WHEN** la localisation est demandée pour un index qui ne correspond plus à une directive du
  `Snapshot` (index périmé ou hors bornes)
- **THEN** la demande retourne `CoreError::NoSource` avec cet index et aucun fichier n'est modifié
