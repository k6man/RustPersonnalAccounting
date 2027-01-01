# Spec Delta: parcourir-journal

## ADDED Requirements

### Requirement: Filtres repliables
Le système SHALL afficher la barre de filtres repliée par défaut dans l'onglet Journal,
déployée par la touche `/`, repliée par `Esc` ou un clic extérieur. Quand un filtre est actif
et que la barre est repliée, un badge « FILTRE ACTIF » MUST être affiché à côté du résumé
du nombre de transactions.

#### Scenario: Barre repliée par défaut
- **WHEN** l'utilisateur ouvre l'onglet Journal
- **THEN** la barre de filtres est repliée (1 ligne au lieu de 5)

#### Scenario: Déploiement des filtres
- **WHEN** l'utilisateur presse `/` dans l'onglet Journal
- **THEN** la barre de filtres se déploie avec tous les champs de filtrage

#### Scenario: Repli par Échap
- **WHEN** la barre de filtres est déployée et que l'utilisateur presse `Esc`
- **THEN** la barre de filtres se replie sans changer d'écran

#### Scenario: Badge filtre actif
- **WHEN** un filtre est actif et que la barre est repliée
- **THEN** le badge « FILTRE ACTIF » est affiché à côté du résumé

### Requirement: Hints clavier au lieu des boutons
Le système SHALL afficher les raccourcis clavier pour modifier et supprimer une transaction
sous forme de hints texte (« Entrée: modif · Suppr: suppr »), sans boutons cliquables.
La barre d'action avec les boutons `[Modifier]` et `[Supprimer]` MUST être supprimée.

#### Scenario: Hints clavier affichés
- **WHEN** l'onglet Journal est affiché
- **THEN** les hints « Entrée: modif · Suppr: suppr · /: filtres · ?: aide » sont visibles
- **AND** les boutons `[Modifier]` et `[Supprimer]` ne sont pas affichés

#### Scenario: Résumé sur deux lignes
- **WHEN** l'onglet Journal est affiché
- **THEN** le résumé des transactions et les hints clavier sont sur deux lignes séparées
