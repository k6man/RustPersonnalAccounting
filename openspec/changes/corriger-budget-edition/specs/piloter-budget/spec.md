# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Affichage à fenêtre réduite
Le système MUST NOT paniquer lorsque la zone visible de la grille budgétaire est plus petite que ses
en-têtes ; la sélection et le défilement MUST rester bornés à des lignes existantes.

#### Scenario: Fenêtre trop courte
- **WHEN** la hauteur disponible pour le tableau ne permet d'afficher aucune ligne
- **THEN** le rendu se fait sans panic et la sélection reste sur une ligne valide (ou aucune ligne quand la grille est vide)
