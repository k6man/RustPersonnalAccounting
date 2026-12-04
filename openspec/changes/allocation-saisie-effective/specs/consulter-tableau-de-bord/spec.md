# Spec Delta

## MODIFIED Requirements

### Requirement: Onglet Épargne / Allocations
Le système SHALL proposer un onglet « Épargne / Allocations » accessible par Ctrl+9 / F9 (et clic souris dans la barre d'onglets), affichant la répartition de l'épargne non bloquée en enveloppes d'allocations et l'épargne bloquée à part.

#### Scenario: Affichage de l'onglet
- **WHEN** l'utilisateur appuie sur Ctrl+9 ou F9
- **THEN** l'onglet « Épargne / Allocations » devient l'écran actif

#### Scenario: Contenu de l'onglet
- **WHEN** l'onglet est affiché
- **THEN** il montre :
  - Épargne disponible (somme LivretA + LDD)
  - Tableau des enveloppes : nom, montant alloué, % du total alloué
  - Total alloué, reste non alloué (disponible − alloué, négatif si dépassement)
  - Épargne bloquée (somme comptes Assets:Epargne:Bloque:*)
  - Patrimonio net inchangé (hérité de l'existant)

#### Scenario: Édition inline d'une enveloppe
- **WHEN** l'utilisateur appuie sur Entrée sur une ligne enveloppe
- **THEN** un champ de saisie prérempli avec le montant courant apparaît et la première frappe **remplace** cette valeur (pas de concaténation)
- **AND** validation (Entrée) écrit la nouvelle allocation, Échap annule sans rien écrire

#### Scenario: Création d'une nouvelle enveloppe
- **WHEN** l'utilisateur actionne « Nouvelle enveloppe » (touche N ou bouton)
- **THEN** une ligne d'édition apparaît et reste affichée pendant les deux phases : saisie du nom (invite « Nom de l'enveloppe »), puis du montant (invite « Montant en € »)
- **AND** le montant saisi est rendu à chaque frappe, puis Entrée écrit l'allocation

#### Scenario: Suppression d'une enveloppe
- **WHEN** l'utilisateur actionne « Supprimer » sur une enveloppe (touche Suppr ou clic sur la ligne)
- **THEN** une modale de confirmation ; si confirmée → suppression physique de l'enveloppe du fichier allocations
- **AND** toute touche autre qu'Entrée annule la modale sans rien écrire
