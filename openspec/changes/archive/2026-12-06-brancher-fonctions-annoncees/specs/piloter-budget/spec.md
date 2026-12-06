# Spec Delta

## ADDED Requirements

### Requirement: Navigation entre les années budgétaires

Le système SHALL permettre de changer l'année affichée dans la grille budgétaire sans quitter
l'écran, parmi les années qui portent des directives de budget, l'année civile et l'année civile + 1,
et MUST rester borné à cette liste. L'année affichée MUST rester stable pendant l'édition d'une
cellule ou d'un commentaire. Une année sans directive MUST afficher un état explicite, jamais un
écran vide.

#### Scenario: Année suivante

- **WHEN** l'utilisateur demande l'année suivante depuis une année budgétée
- **THEN** la grille affiche cette année et le même mois reste sélectionné

#### Scenario: Année sans budget

- **WHEN** l'année affichée ne porte aucune directive de budget
- **THEN** l'écran indique qu'aucun budget n'existe pour cette année et propose la duplication

#### Scenario: Bornes de la navigation

- **WHEN** l'utilisateur demande l'année précédant la plus ancienne ou l'année suivant la plus récente
- **THEN** l'année affichée ne change pas

### Requirement: Duplication depuis l'écran Budget

Le système SHALL proposer depuis l'écran Budget la duplication des budgets de l'année affichée vers
l'année suivante, avec un pourcentage d'ajustement et un pas d'arrondi strictement positif saisis
dans une modale. Il MUST vérifier avant toute écriture que l'année cible est vide de directives. En
cas de succès, l'année cible devient l'année affichée et l'écran reste sur le Budget ; en cas
d'annulation ou de refus, aucune écriture n'a lieu.

#### Scenario: Génération réussie

- **WHEN** l'utilisateur valide la duplication avec un pourcentage nul et un pas valide vers une année cible vide
- **THEN** le fichier de l'année cible et son include sont créés, la grille de l'année cible s'affiche et un retour de succès est montré

#### Scenario: Année cible déjà budgétée

- **WHEN** l'année cible contient déjà des directives de budget
- **THEN** la duplication est refusée avant écriture et un motif est affiché

#### Scenario: Pas d'arrondi invalide

- **WHEN** l'utilisateur valide avec un pas inférieur ou égal à zéro
- **THEN** la duplication est refusée sans écriture

#### Scenario: Annulation

- **WHEN** l'utilisateur ferme la modale sans valider
- **THEN** aucune commande d'écriture n'est envoyée

### Requirement: Rollover affiché et basculable

Le système SHALL afficher, pour les postes dont la famille a le rollover activé, une marque sur la
ligne et le disponible cumulé du mois sélectionné. Il SHALL permettre de basculer la préférence de la
famille de la ligne sélectionnée depuis l'écran Budget et MUST la persister dans la configuration de
l'application, sans écriture dans le ledger ; le rendu MUST refléter le changement immédiatement.

#### Scenario: Activation du rollover

- **WHEN** l'utilisateur bascule le rollover sur une ligne dont la famille est désactivée
- **THEN** la préférence de cette famille est enregistrée comme active et un retour de succès est affiché

#### Scenario: Affichage du disponible

- **WHEN** la famille de la ligne sélectionnée a le rollover actif
- **THEN** la ligne porte une marque et le disponible cumulé du mois sélectionné est affiché

#### Scenario: Désactivation du rollover

- **WHEN** l'utilisateur bascule le rollover sur une ligne dont la famille est active
- **THEN** la préférence est enregistrée comme inactive et la marque disparaît au rendu suivant
