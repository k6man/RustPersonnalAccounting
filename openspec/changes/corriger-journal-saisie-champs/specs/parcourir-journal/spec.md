# Spec Delta

## MODIFIED Requirements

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
