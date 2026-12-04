# consulter-tableau-de-bord Specification

## Purpose
Voir d'un coup d'œil où en est le foyer : soldes clés, plafonds d'épargne, patrimoine net, budget du mois et tendance.

## Requirements

### Requirement: Soldes des comptes clés
Le système SHALL afficher les soldes en fin de ledger des comptes clés (compte courant, Livret A, LDD).

#### Scenario: Ledger d'exemple
- **WHEN** le ledger d'exemple est chargé
- **THEN** les soldes reflètent le dernier jour transactionné

### Requirement: Jauges de plafond à trois états
Le système SHALL afficher pour chaque compte plafonné une jauge d'état « normal » (< 90 %), « alerte »
(90–100 %) ou « dépassement » (> 100 %), calculée sur le solde réel et jamais sur un budget.

#### Scenario: Seuil d'alerte
- **WHEN** un compte atteint 90 % de son plafond
- **THEN** la jauge passe à l'état alerte

#### Scenario: Remplissage borné
- **WHEN** le solde dépasse le plafond
- **THEN** la fraction affichée est plafonnée à 1 et l'état est dépassement

### Requirement: Patrimoine net
Le système SHALL calculer le patrimoine net comme Σ Assets − Σ Liabilities en EUR, Equity exclu.

#### Scenario: Equity d'ouverture
- **WHEN** le compte d'ouverture porte le capital historique
- **THEN** il n'entre pas dans le patrimoine net

### Requirement: Budget vs réel du mois courant
Le système SHALL afficher le budget vs réel du mois courant trié par postes les plus tendus (dépassements
d'abord), avec total budgété, total réel et reste à dépenser (négatif si dépassement global).

#### Scenario: Poste en dépassement
- **WHEN** un poste dépasse son budget
- **THEN** il apparaît avant les postes sous budget

### Requirement: Courbe du patrimoine
Le système SHALL tracer le patrimoine net par fin de mois, du premier au dernier mois transactionné, sur
24 points au plus, calculé en une passe incrémentale O(transactions).

#### Scenario: Historique long
- **WHEN** le ledger couvre plus de 24 mois
- **THEN** seuls les 24 derniers points sont affichés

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
