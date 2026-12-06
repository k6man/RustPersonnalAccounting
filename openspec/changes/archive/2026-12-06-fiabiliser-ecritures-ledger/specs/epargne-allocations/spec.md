# Spec Delta

## MODIFIED Requirements

### Requirement: Lecture du fichier allocations
Le système SHALL lire le fichier `allocations_epargnes.beancount` (inclus dans `main.beancount`) et extraire la dernière valeur datée de chaque enveloppe via les directives `custom "allocation" "Nom" montant devise`. Les directives dont la devise n'est pas l'euro MUST NOT être comptées comme des euros.

#### Scenario: Fichier allocations présent avec plusieurs enveloppes
- **WHEN** le ledger contient un include `allocations_epargnes.beancount` avec plusieurs directives allocation datées
- **THEN** le système retourne un dictionnaire {nom_enveloppe → montant} avec la valeur la plus récente par nom

#### Scenario: Fichier allocations absent
- **WHEN** aucun include `allocations_epargnes.beancount` n'existe dans le ledger
- **THEN** le système retourne un dictionnaire vide sans erreur

#### Scenario: Enveloppe à zéro
- **WHEN** une directive allocation a un montant `0.00 EUR`
- **THEN** l'enveloppe est présente dans le dictionnaire avec valeur zéro

#### Scenario: Devise autre que l'euro
- **WHEN** une directive allocation porte `100 USD`
- **THEN** elle n'est pas comptée dans le dictionnaire des enveloppes en euros

### Requirement: Écriture d'une allocation (création ou mise à jour)
Le système SHALL ajouter une ligne `custom "allocation" "Nom" montant devise` datée du jour dans `allocations_epargnes.beancount`, triée par (date, nom), sans modifier les lignes historiques. Si l'enveloppe a déjà une ligne postérieure au jour, la nouvelle ligne MUST porter cette date et être insérée après elle. Le montant saisi MUST accepter la virgule décimale et les espaces de milliers, et un montant négatif MUST être refusé sans écriture.

#### Scenario: Nouvelle enveloppe
- **WHEN** l'utilisateur crée l'enveloppe "Voiture" à 15 000 €
- **THEN** une ligne `2026-11-22 custom "allocation" "Voiture" 15000.00 EUR` est ajoutée en fin de fichier

#### Scenario: Mise à jour enveloppe existante
- **WHEN** l'utilisateur change "Vacances" de 2 400 € à 3 000 €
- **THEN** une nouvelle ligne datée du jour avec 3 000 € est ajoutée, l'ancienne ligne reste dans l'historique

#### Scenario: Enveloppe datée dans le futur
- **WHEN** l'enveloppe "Travaux" a une ligne datée après aujourd'hui et que l'utilisateur saisit un nouveau montant
- **THEN** la nouvelle ligne prend la dernière date de l'enveloppe et la valeur relue est le nouveau montant

#### Scenario: Montant à zéro (suppression logique)
- **WHEN** l'utilisateur met "Études" à 0 €
- **THEN** une ligne `2026-11-22 custom "allocation" "EtudesEnfants" 0.00 EUR` est ajoutée

#### Scenario: Montant saisi avec une virgule
- **WHEN** l'utilisateur saisit `1 200,50` dans le champ montant d'une enveloppe
- **THEN** le montant retenu est `1200.50` et l'écriture est demandée avec cette valeur

#### Scenario: Montant négatif refusé
- **WHEN** l'utilisateur saisit un montant négatif pour une enveloppe
- **THEN** aucune écriture n'est demandée, le champ reste en édition et un motif est affiché

### Requirement: Suppression physique d'une enveloppe
Le système SHALL, sur demande explicite, réécrire `allocations_epargnes.beancount` en ne conservant que la dernière ligne de chaque enveloppe **sauf** celle à supprimer (toutes ses lignes historiques sont retirées). La suppression MUST reconnaître les lignes d'enveloppe quel que soit leur espacement, et la sélection de l'écran MUST rester dans les bornes de la liste après la suppression.

#### Scenario: Suppression d'une enveloppe
- **WHEN** l'utilisateur supprime l'enveloppe "Voiture"
- **THEN** le fichier ne contient plus aucune ligne pour "Voiture", les autres enveloppes conservent leur dernière valeur

#### Scenario: Dernière enveloppe de la liste
- **WHEN** l'utilisateur supprime la dernière enveloppe affichée
- **THEN** la sélection se porte sur la nouvelle dernière ligne, ou sur aucune si la liste est vide
