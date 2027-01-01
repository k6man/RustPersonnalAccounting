# Spec Delta: parcourir-journal

## ADDED Requirements

### Requirement: Filtres en overlay
Le système SHALL afficher les filtres dans une overlay modale (popup centré) ouverte par la
touche `/` dans l'onglet Journal. L'overlay MUST se fermer sur `Esc` ou un clic extérieur.
Les filtres restent appliqués même quand l'overlay est fermé. Quand un filtre est actif,
un badge « FILTRE ACTIF » MUST être affiché à côté du résumé du nombre de transactions.

#### Scenario: Ouverture de l'overlay de filtres
- **WHEN** l'utilisateur presse `/` dans l'onglet Journal
- **THEN** un overlay modale affiche tous les champs de filtrage

#### Scenario: Fermeture par Échap
- **WHEN** l'overlay de filtres est affiché et que l'utilisateur presse `Esc`
- **THEN** l'overlay se ferme sans changer d'écran

#### Scenario: Filtres appliqués hors overlay
- **WHEN** un filtre est défini et que l'overlay est fermé
- **THEN** les transactions sont filtrées selon les critères définis

#### Scenario: Badge filtre actif
- **WHEN** un filtre est actif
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
