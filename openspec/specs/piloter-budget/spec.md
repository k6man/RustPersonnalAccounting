# piloter-budget Specification

## Purpose
Construire et suivre le budget annuel : lire la grille postes × 12 mois, ajuster une cellule, commenter un poste, reporter le non-dépensé et préparer l'année suivante.

## Requirements

### Requirement: Grille postes × 12 mois
Le système SHALL construire, pour une année, une grille où chaque cellule contient le budget effectif
du mois, le réel, l'écart restant et la fraction consommée, via une comparaison mensuelle sur la
fenêtre `[1er du mois, 1er du mois suivant)` avec `children = true`.

#### Scenario: Poste sans directive en vigueur
- **WHEN** aucun budget n'est en force sur un mois pour un poste
- **THEN** la cellule vaut zéro

#### Scenario: Directive datée en milieu de mois
- **WHEN** une directive prend effet en milieu de mois
- **THEN** le budget du mois est mensualisé au prorata par jour, sur la durée calendaire du mois

#### Scenario: Réel avant le début d'effet
- **WHEN** des dépenses précèdent le début d'effet du budget
- **THEN** elles ne sont pas comptées dans le réel de la cellule

### Requirement: Agrégation hiérarchique
Le système SHALL agréger les sous-postes dans un poste parent (addition) sans absorber les lignes
enfants ; un budget intermédiaire MUST NOT être re-sommé par-dessus son agrégat. L'édition de la
cellule d'un poste parent MUST porter sur sa **part propre** — agrégat moins la somme des budgets
de ses sous-postes — et MUST laisser les budgets des enfants inchangés.

#### Scenario: Parent avec sous-postes
- **WHEN** un compte parent et ses enfants sont budgétés
- **THEN** chaque poste garde sa propre ligne et le parent reflète l'agrégat de sa sous-arborescence

#### Scenario: Édition de la part propre d'un parent
- **WHEN** un parent agrège 50 (30 propres + 20 d'un enfant) et l'utilisateur saisit 40 sur sa cellule
- **THEN** seule la directive propre du parent passe à 40, l'enfant reste à 20 et la cellule affiche 60

#### Scenario: Préremplissage de la part propre
- **WHEN** l'utilisateur ouvre l'édition d'une cellule de parent agrégé
- **THEN** le champ est prérempli avec la part propre du parent, jamais avec l'agrégat affiché

### Requirement: Rollover « cumul annuel »
Le système SHALL calculer `disponible(m) = report_initial + Σ budget(1..m) − Σ réel(1..m)` ; le report
peut être négatif et ne franchit pas les années.

#### Scenario: Mois sous le budget
- **WHEN** un mois est sous son budget
- **THEN** le disponible des mois suivants augmente de l'écart

#### Scenario: Dépassement
- **WHEN** un mois dépasse son budget
- **THEN** le disponible des mois suivants diminue, jusqu'à devenir négatif si nécessaire

### Requirement: Budget d'épargne
Le système SHALL permettre un budget sur les comptes `Assets:Epargne:*` destinataires du transfert
(seconde patte). Les intérêts crédités sur le même compte gonflent son réel ; aucune note
spécifique n'est affichée pour l'instant.

#### Scenario: Compte d'épargne budgété
- **WHEN** une ligne de grille porte sur `Assets:Epargne:LivretA`
- **THEN** la ligne est budgétée et son réel inclut les intérêts crédités

### Requirement: Calendrier sûr
Le système MUST NOT paniquer sur un mois ou une année hors bornes ; les fonctions de calendrier
retournent `Option<NaiveDate>`.

#### Scenario: Mois invalide
- **WHEN** un mois hors 1..=12 est fourni
- **THEN** la fonction retourne `None`

#### Scenario: Année hors bornes
- **WHEN** la grille budgétaire est construite pour une année que le calendrier ne représente pas
- **THEN** la construction aboutit à une grille vide, sans panic

### Requirement: Modification d'une cellule
Le système SHALL modifier une cellule (mois, compte, devise) en visant la directive de budget en
vigueur au 1er du mois : réécriture sur place si elle est datée du 1er, insertion d'une directive
`monthly` au 1er sinon, sans effet rétroactif. L'édition MUST NOT réécrire une directive datée après
le 1er et MUST préremplir le champ avec le montant brut de la directive visée.

#### Scenario: Directive existante le même mois
- **WHEN** une directive `budget` datée du 1er du mois existe pour le compte et la devise édités
- **THEN** seul son montant change, l'intervalle est conservé, et un montant identique laisse le fichier inchangé

#### Scenario: Pas de directive ce mois
- **WHEN** aucune directive n'existe au 1er du mois
- **THEN** une nouvelle directive `monthly` du compte et de la devise édités est insérée, la précédente restant valide avant sa date

#### Scenario: Directive héritée d'un mois antérieur
- **WHEN** le budget du mois vient d'une directive datée d'un mois ou d'une année antérieure
- **THEN** le champ est prérempli avec le montant brut de cette directive et la validation insère une directive au 1er du mois édité, sans modifier les mois déjà couverts

#### Scenario: Supersession en cours de mois
- **WHEN** une directive prend effet après le 1er du mois édité
- **THEN** la cellule est signalée comme mixte, l'édition ne réécrit que la directive en vigueur au 1er (ou en insère une), la directive mi-mois reste intacte et l'écran avertit avant l'écriture que la saisie ne couvre que le début du mois

#### Scenario: Préremplissage sans changement
- **WHEN** l'utilisateur ouvre puis valide la cellule d'un mois couvert par une directive antérieure
- **THEN** le champ contenait le montant brut de cette directive (pas la valeur proratisée affichée) et le fichier reste identique octet pour octet

#### Scenario: Remise à zéro
- **WHEN** l'utilisateur saisit 0 sur une cellule
- **THEN** la directive écrite porte `0.00` et la devise de la ligne, explicitement

#### Scenario: Deux devises, même date et même compte
- **WHEN** deux directives de budget partagent la date et le compte mais diffèrent par la devise
- **THEN** l'édition d'une ligne ne modifie que la directive de sa devise, l'autre restant identique

#### Scenario: Insertion dans la devise de la ligne
- **WHEN** une cellule d'une ligne en `USD` sans directive est éditée
- **THEN** la directive insérée porte `USD`, jamais `EUR`

#### Scenario: Confirmation du diff
- **WHEN** l'utilisateur valide une cellule dans la TUI
- **THEN** un diff de confirmation lui est présenté avant l'envoi de la commande d'écriture

### Requirement: Commentaires de lignes budgétaires
Le système SHALL stocker le commentaire d'un poste comme une ligne `; note` immédiatement au-dessus de
la première directive du compte dans le fichier de l'année (versionné avec le ledger). Un texte vide
supprime le commentaire.

#### Scenario: Commentaire non adjacent
- **WHEN** une ligne vide ou un `#` sépare le commentaire de la directive
- **THEN** il n'est rattaché à aucune directive

#### Scenario: Commentaire multi-lignes édité à la main
- **WHEN** plusieurs lignes `;` contiguës précèdent la directive
- **THEN** la lecture les joint, et l'écriture n'en produit qu'une

### Requirement: Duplication d'année
Le système SHALL dupliquer les budgets en vigueur pendant l'année N vers N+1, avec un pourcentage
d'ajustement (positif, négatif ou nul) et un arrondi au multiple supérieur d'un pas strictement
positif, sortie triée par (date, compte). L'année cible MUST NOT contenir de directive budgétaire.

#### Scenario: Pas invalide
- **WHEN** le pas d'arrondi est inférieur ou égal à zéro
- **THEN** la duplication échoue avec `InvalidStep`

#### Scenario: Année source vide
- **WHEN** aucun budget n'est en vigueur pendant l'année source
- **THEN** la duplication échoue avec `EmptySourceYear`

#### Scenario: Année cible déjà budgétée
- **WHEN** l'année cible contient déjà des directives de budget
- **THEN** la duplication est refusée (`Conflict`), sans écrasement silencieux

#### Scenario: Copie exacte
- **WHEN** le pourcentage vaut 0
- **THEN** les montants sont recopiés à l'identique (opération idempotente)

#### Scenario: Budget hérité de l'année précédente
- **WHEN** une directive datée de septembre N−1 est encore en vigueur en janvier N et qu'aucune directive de N ne la remplace avant juillet N
- **THEN** la duplication crée une directive au 1er janvier N+1 avec son montant et une autre au 1er juillet N+1 pour la directive de juillet N, janvier–juin N+1 n'étant pas à zéro

#### Scenario: Directives datées de l'année source
- **WHEN** une directive prend effet le 15 mars de l'année N
- **THEN** la duplication la recopie le 15 mars de N+1

### Requirement: Écriture d'une nouvelle année
Le système SHALL créer `budgets/AAAA.beancount` et ajouter l'include correspondant dans `main.beancount`
en une seule mutation pré-vérifiée ; il MUST refuser d'écraser un fichier existant ou d'écrire zéro directive.
L'include MUST être reconnu comme déjà présent s'il existe à l'identique, s'il porte un commentaire de
fin de ligne, ou si un glob `budgets/*.beancount` couvre l'année ; un include en double MUST NOT être
ajouté (le loader le rejette comme erreur fatale).

#### Scenario: Fichier cible existant
- **WHEN** `budgets/AAAA.beancount` existe déjà
- **THEN** l'écriture est refusée avec un message demandant de le supprimer ou de l'éditer

#### Scenario: Include déjà couvert par un glob
- **WHEN** `main.beancount` contient `include "budgets/*.beancount"` et l'année cible n'a pas encore de fichier
- **THEN** le fichier d'année est créé sans ajouter de ligne `include`

#### Scenario: Include avec commentaire de fin de ligne
- **WHEN** `main.beancount` contient `include "budgets/AAAA.beancount"  # budgets`
- **THEN** l'include est reconnu et n'est pas dupliqué

### Requirement: Compatibilité Fava
Le système SHALL conserver le format `custom "budget" Compte "interval" montant devise`, une directive par ligne.

#### Scenario: Round-trip
- **WHEN** une cellule est modifiée à valeur égale
- **THEN** le fichier est identique octet pour octet

### Requirement: Affichage à fenêtre réduite
Le système MUST NOT paniquer lorsque la zone visible de la grille budgétaire est plus petite que ses
en-têtes ; la sélection et le défilement MUST rester bornés à des lignes existantes.

#### Scenario: Fenêtre trop courte
- **WHEN** la hauteur disponible pour le tableau ne permet d'afficher aucune ligne
- **THEN** le rendu se fait sans panic et la sélection reste sur une ligne valide (ou aucune ligne quand la grille est vide)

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
