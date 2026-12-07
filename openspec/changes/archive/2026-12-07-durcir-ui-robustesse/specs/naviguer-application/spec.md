# Spec Delta

## ADDED Requirements

### Requirement: Restauration du terminal
Le système SHALL restaurer le terminal — mode cooked, écran principal, curseur visible et capture
souris désactivée — à la sortie normale, sur erreur de démarrage et sur panic, chaque restauration
s'exécutant indépendamment des autres.

#### Scenario: Panic en cours d'exécution
- **WHEN** l'application panique alors que le terminal est en mode raw
- **THEN** le terminal revient en mode cooked et l'écran principal est rétabli avant la fin du processus

#### Scenario: Échec au démarrage
- **WHEN** l'initialisation du terminal échoue après `enable_raw_mode`
- **THEN** le mode cooked et l'écran principal sont rétablis, et l'erreur est affichée sans laisser le terminal corrompu
