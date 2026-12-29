# Spec Delta

## Purpose

Permet à l'utilisateur de consulter et interagir avec les écrans métier (tableau de bord, journal, saisie, budget, rapports, graphiques, git, import, épargne) via l'interface graphique egui, avec les mêmes fonctionnalités que le TUI.

## ADDED Requirements

### Requirement: Écran Tableau de bord
Le système SHALL afficher un tableau de bord présentant les soldes des comptes clés, les jauges de plafond, le patrimoine net, le budget vs réel du mois courant, et la courbe du patrimoine — avec des composants graphiques egui (labels, progress bars, plots).

#### Scenario: Affichage des soldes
- **WHEN** l'utilisateur ouvre l'application sur l'écran Tableau de bord
- **THEN** les soldes des comptes clés (compte courant, Livret A, LDD) sont affichés avec leur montant en EUR

#### Scenario: Jauge de plafond
- **WHEN** un compte a un plafond défini et que son solde atteint 95 % du plafond
- **THEN** une jauge visuelle orange/rouge est affichée pour ce compte

#### Scenario: Courbe du patrimoine
- **WHEN** l'utilisateur consulte le tableau de bord
- **THEN** un graphique en courbe montre l'évolution du patrimoine net par fin de mois

### Requirement: Écran Journal
Le système SHALL afficher la liste des transactions du ledger dans un tableau egui, avec possibilité de filtrer par compte, période, ou texte libre.

#### Scenario: Liste des transactions
- **WHEN** l'utilisateur ouvre l'écran Journal
- **THEN** un tableau affiche les transactions triées par date décroissante avec date, libellé, comptes et montants

#### Scenario: Filtrage
- **WHEN** l'utilisateur saisit « courses » dans le champ de filtre
- **THEN** seule les transactions contenant « courses » dans leur libellé ou tags sont affichées

### Requirement: Écran Saisie
Le système SHALL fournir un formulaire egui pour saisir une nouvelle transaction : date, libellé, et liste de postings (compte + montant), avec validation à la sauvegarde.

#### Scenario: Saisie d'une transaction
- **WHEN** l'utilisateur remplit le formulaire de saisie (date, libellé, postings) et clique « Sauvegarder »
- **THEN** la transaction est écrite dans le ledger et un message de succès s'affiche

#### Scenario: Validation des postings
- **WHEN** l'utilisateur saisit des postings dont la somme n'est pas nulle
- **THEN** un message d'erreur indique que les postings doivent être équilibrés

### Requirement: Écran Budget
Le système SHALL afficher une grille egui des budgets par catégorie et par mois, avec possibilité de modifier les cellules budgétaires.

#### Scenario: Consultation du budget
- **WHEN** l'utilisateur ouvre l'écran Budget pour l'année 2026
- **THEN** une grille montre les catégories en lignes et les mois en colonnes avec les montants budgétés

#### Scenario: Édition d'une cellule
- **WHEN** l'utilisateur double-clique sur une cellule budgétaire et saisit un nouveau montant
- **THEN** la valeur est mise à jour dans le fichier de budget

### Requirement: Écran Rapports
Le système SHALL afficher des rapports analytiques (dépenses par catégorie, évolution mensuelle) avec des graphiques egui.

#### Scenario: Rapport par catégorie
- **WHEN** l'utilisateur ouvre l'écran Rapports et sélectionne « Dépenses par catégorie »
- **THEN** un graphique en barres montre la répartition des dépenses par catégorie pour la période sélectionnée

### Requirement: Écran Graphiques
Le système SHALL afficher des graphiques egui interactifs (courbes, barres)based sur les données du ledger.

#### Scenario: Graphique interactif
- **WHEN** l'utilisateur ouvre l'écran Graphiques
- **THEN** des graphiques interactifs sont affichés permettant de zoomer, survoler pour voir les valeurs

### Requirement: Écran Git
Le système SHALL afficher le statut git du ledger (fichiers modifiés, non trackés) et permettre de committer les changements.

#### Scenario: Statut git
- **WHEN** l'utilisateur ouvre l'écran Git
- **THEN** la liste des fichiers modifiés/non trackés est affichée

#### Scenario: Commit
- **WHEN** l'utilisateur saisit un message de commit et clique « Committer »
- **THEN** les changements sont committés dans le dépôt git du ledger

### Requirement: Écran Import
Le système SHALL fournir une interface egui pour importer un relevé bancaire : sélection du fichier, profil d'import, aperçu des transactions, confirmation.

#### Scenario: Import de relevé
- **WHEN** l'utilisateur sélectionne un fichier de relevé et un profil d'import, puis clique « Importer »
- **THEN** un aperçu des transactions extraites est affiché pour confirmation

#### Scenario: Confirmation d'import
- **WHEN** l'utilisateur valide l'aperçu des transactions importées
- **THEN** les transactions sont écrites dans le ledger

### Requirement: Écran Épargne / Allocations
Le système SHALL afficher la répartition de l'épargne en enveloppes d'allocations et l'épargne bloquée, avec des composants visuels egui.

#### Scenario: Vue épargne
- **WHEN** l'utilisateur ouvre l'écran Épargne / Allocations
- **THEN** les enveloppes d'allocations sont affichées avec leurs montants et jauges de progression
