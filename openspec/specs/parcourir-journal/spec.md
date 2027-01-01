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

### Requirement: Saisie rapide en overlay
Le système SHALL permettre de saisir une nouvelle transaction sans quitter l'onglet Journal, via un
overlay ouvert par la touche `n`. L'overlay affiche le formulaire complet (Date, Flag, Tiers, Libellé,
Tags, Liens, Postings) avec le Flag positionné à droite de la Date sur la même ligne. Le Flag est
initialisé à `!` (à vérifier). La deuxième ligne de posting est pré-remplie avec le compte d'équilibrage
par défaut depuis la configuration. Les champs Tags et Liens sont repliables via `Ctrl+E`.

#### Scenario: Ouverture de l'overlay
- **WHEN** l'utilisateur presse `n` dans l'onglet Journal
- **THEN** l'overlay de saisie s'ouvre avec un brouillon vierge daté du jour et flag `!`

#### Scenario: Flag à droite de la Date
- **WHEN** l'overlay est affiché
- **THEN** les champs Date et Flag sont sur la même ligne, Flag à droite de Date

#### Scenario: Compte d'équilibrage pré-rempli
- **WHEN** l'utilisateur ajoute une deuxième ligne de posting
- **THEN** le compte est pré-rempli avec `compte_equilibrage_defaut` de la configuration

#### Scenario: Repli des champs Tags et Liens
- **WHEN** l'utilisateur presse `Ctrl+E` dans l'overlay
- **THEN** la section Tags et Liens est repliée ou déployée

#### Scenario: Fermeture par Échap
- **WHEN** l'utilisateur presse Échap dans l'overlay
- **THEN** l'overlay se ferme sans écrire et le Journal redevient actif

#### Scenario: Enregistrement depuis l'overlay
- **WHEN** l'utilisateur actionne « Enregistrer » (Entrée sur le champ Postings)
- **THEN** la transaction est écrite et l'overlay se ferme, retour au Journal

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
