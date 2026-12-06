# parcourir-journal Specification

## Purpose
Retrouver les transactions déjà enregistrées, puis les modifier ou les supprimer sans jamais toucher une autre ligne.

## Requirements

### Requirement: Liste des transactions

Le système SHALL afficher les transactions filtrées dans l'ordre du ledger avec date, tiers, libellé,
comptes, tags et flag, par pages de 100 lignes, et indiquer le total filtré et le total général.

#### Scenario: Plus de 50 transactions

- **WHEN** le ledger contient plus de 50 transactions
- **THEN** la limite fixe de 50 lignes n'existe plus et la première page affiche jusqu'à 100 lignes

#### Scenario: Plus de 100 transactions

- **WHEN** le ledger contient plus de 100 transactions
- **THEN** elles sont accessibles par pages successives

#### Scenario: Totaux affichés

- **WHEN** un filtre est actif
- **THEN** la ligne d'information affiche le nombre de transactions filtrées et le nombre total de transactions du journal

### Requirement: Navigation clavier et molette
Le système SHALL déplacer la sélection par les flèches et par la molette de souris, via les mêmes
fonctions de déplacement, bornée à la dernière ligne affichée ; un clic gauche MUST sélectionner la
ligne effectivement cliquée, y compris lorsque le tableau a défilé à l'intérieur de la page.

#### Scenario: Molette
- **WHEN** l'utilisateur fait défiler la molette vers le bas
- **THEN** la sélection descend, bornée à la dernière ligne affichée

#### Scenario: Clic après défilement
- **WHEN** l'utilisateur a fait défiler le tableau du journal puis clique une ligne visible
- **THEN** la ligne cliquée est sélectionnée, et non celle qui occupe la même position avant défilement

### Requirement: Modification par empreinte

Le système SHALL ouvrir la transaction sélectionnée dans la Saisie (Entrée) et la relocaliser par
empreinte (date, tiers, libellé, montant du plus grand posting) au moment de l'écriture, afin de ne
jamais réécrire une autre ligne, y compris pour deux transactions jumelles le même jour. La barre
d'action de l'écran SHALL proposer une commande de modification de la transaction sélectionnée.

#### Scenario: Directives avant les transactions

- **WHEN** des directives non-transactions précèdent les transactions dans le ledger
- **THEN** l'action vise la bonne ligne car la position d'affichage n'est pas confondue avec l'index du ledger

#### Scenario: Empreinte introuvable

- **WHEN** le ledger a changé et l'empreinte ne correspond plus
- **THEN** l'opération est refusée sans écriture

#### Scenario: Bouton Modifier

- **WHEN** l'utilisateur actionne « Modifier » sur la transaction sélectionnée
- **THEN** la Saisie s'ouvre pré-remplie avec cette transaction, comme avec Entrée

### Requirement: Suppression avec confirmation

Le système SHALL demander une confirmation modale avant de supprimer (Suppr ou commande de la barre
d'action) : Entrée confirme, toute autre touche annule, un clic gauche annule, et Ctrl+C reste
prioritaire. La position d'affichage est stockée dans la modale et l'index du ledger n'est résolu qu'à
la confirmation.

#### Scenario: Annulation

- **WHEN** l'utilisateur presse une autre touche qu'Entrée dans la modale
- **THEN** aucune suppression n'a lieu

#### Scenario: Suppression depuis la barre d'action

- **WHEN** l'utilisateur actionne « Supprimer » sur la transaction sélectionnée
- **THEN** la modale de confirmation s'ouvre pour cette transaction et rien n'est écrit avant confirmation

### Requirement: Filtres du journal
Le système SHALL filtrer par texte (tiers + libellé, insensible à la casse), préfixe de compte, tag exact,
bornes de dates et bornes de montant inclusives, avec un parsing tolérant ; un champ vide désactive son
filtre. Les bornes MUST conserver le texte saisi et rester inactives tant qu'elles sont incomplètes ou
invalides ; les montants MUST accepter la virgule décimale et les séparateurs de milliers.

#### Scenario: Filtre combiné
- **WHEN** un texte et une borne de date sont actifs
- **THEN** seules les transactions satisfaisant les deux sont affichées

#### Scenario: Date en cours de frappe
- **WHEN** l'utilisateur tape `2026-0` dans la borne de date minimale
- **THEN** `2026-0` reste affiché dans le champ et la borne ne s'applique pas encore
- **AND** la frappe peut être poursuivie jusqu'à une date complète

#### Scenario: Montant avec virgule et milliers
- **WHEN** l'utilisateur tape `1 234,56` dans une borne de montant
- **THEN** la borne vaut 1234.56 et filtre les transactions au-delà

#### Scenario: Borne invalide
- **WHEN** l'utilisateur tape un texte qui n'est pas une date ou un montant valide dans une borne
- **THEN** le filtre correspondant reste inactif et aucune transaction n'est masquée à tort

### Requirement: Pagination du journal
Le système SHALL paginer par pages de 100 lignes, avec au moins une page même vide, et recaler la page
courante lorsque le total se réduit. Page↑ et Page↓ MUST changer de page et placer la sélection sur la
première ligne de la nouvelle page.

#### Scenario: Filtre réduisant le total
- **WHEN** un filtre réduit le nombre de pages sous la page courante
- **THEN** la page courante est ramenée à la dernière page valide

#### Scenario: Page suivante
- **WHEN** l'utilisateur presse Page↓ depuis la première page
- **THEN** la page suivante s'affiche avec la sélection sur sa première ligne

#### Scenario: Page précédente
- **WHEN** l'utilisateur presse Page↑ depuis la troisième page
- **THEN** la deuxième page s'affiche avec la sélection sur sa première ligne
