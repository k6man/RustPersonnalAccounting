# Spec Delta

## MODIFIED Requirements

### Requirement: Écriture d'une allocation (création ou mise à jour)
Le système SHALL ajouter une ligne `custom "allocation" "Nom" montant devise` datée du jour dans `allocations_epargnes.beancount`, triée par (date, nom), sans modifier les lignes historiques. Le montant saisi MUST accepter la virgule décimale et les espaces de milliers, et un montant négatif MUST être refusé sans écriture.

#### Scenario: Nouvelle enveloppe
- **WHEN** l'utilisateur crée l'enveloppe "Voiture" à 15 000 €
- **THEN** une ligne `2026-11-22 custom "allocation" "Voiture" 15000.00 EUR` est ajoutée en fin de fichier

#### Scenario: Mise à jour enveloppe existante
- **WHEN** l'utilisateur change "Vacances" de 2 400 € à 3 000 €
- **THEN** une nouvelle ligne datée du jour avec 3 000 € est ajoutée, l'ancienne ligne reste dans l'historique

#### Scenario: Montant à zéro (suppression logique)
- **WHEN** l'utilisateur met "Études" à 0 €
- **THEN** une ligne `2026-11-22 custom "allocation" "EtudesEnfants" 0.00 EUR` est ajoutée

#### Scenario: Montant saisi avec une virgule
- **WHEN** l'utilisateur saisit `1 200,50` dans le champ montant d'une enveloppe
- **THEN** le montant retenu est `1200.50` et l'écriture est demandée avec cette valeur

#### Scenario: Montant négatif refusé
- **WHEN** l'utilisateur saisit un montant négatif pour une enveloppe
- **THEN** aucune écriture n'est demandée, le champ reste en édition et un motif est affiché
