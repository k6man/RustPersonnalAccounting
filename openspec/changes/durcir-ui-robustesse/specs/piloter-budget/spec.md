# Spec Delta

## MODIFIED Requirements

### Requirement: Calendrier sûr
Le système MUST NOT paniquer sur un mois ou une année hors bornes ; les fonctions de calendrier
retournent `Option<NaiveDate>`.

#### Scenario: Mois invalide
- **WHEN** un mois hors 1..=12 est fourni
- **THEN** la fonction retourne `None`

#### Scenario: Année hors bornes
- **WHEN** la grille budgétaire est construite pour une année que le calendrier ne représente pas
- **THEN** la construction aboutit à une grille vide, sans panic
