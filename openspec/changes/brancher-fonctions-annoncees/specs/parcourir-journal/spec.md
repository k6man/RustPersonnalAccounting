# Spec Delta

## MODIFIED Requirements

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
