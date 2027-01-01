# saisir-transaction Specification

## Purpose
Enregistrer ou corriger une dépense, un revenu ou un transfert avec une aide à la saisie et un avis immédiat sur la validité du brouillon.

## Requirements

### Requirement: Validation de forme
Le système SHALL signaler : date invalide (attendu AAAA-MM-JJ), libellé vide, flag différent de `*` ou
`!`, compte manquant sur une ligne avec montant, montant illisible, absence de posting, plus d'une ligne
d'équilibrage, déséquilibre par devise, et devises mélangées avec équilibrage automatique. Un brouillon
dont toutes les lignes renseignées ont un compte mais aucun montant MUST être refusé comme absence de
posting, même si une ligne d'équilibrage est laissée vide.

#### Scenario: Brouillon déséquilibré
- **WHEN** les montants ne s'annulent pas et aucune ligne n'est laissée vide
- **THEN** une erreur « déséquilibre » indique le reste par devise

#### Scenario: Ligne entièrement vide
- **WHEN** une ligne n'a ni compte ni montant
- **THEN** elle est ignorée

#### Scenario: Aucun montant saisi
- **WHEN** toutes les lignes renseignées portent un compte et laissent le montant vide
- **THEN** le brouillon est refusé (« au moins un montant ») et aucune transaction sans posting ne peut être enregistrée

### Requirement: Ligne d'équilibrage explicite
Le système SHALL écrire explicitement la contrepartie de la ligne laissée vide avec son montant calculé
(pas de posting élidé), et MUST NOT écrire un posting à 0.00 lorsque le résidu est nul. La deuxième
ligne de posting est pré-remplie avec le compte d'équilibrage par défaut depuis la configuration.

#### Scenario: Une ligne vide
- **WHEN** une ligne est laissée sans montant
- **THEN** elle reçoit l'opposé du résidu de la devise concernée

#### Scenario: Pré-remplissage du compte d'équilibrage
- **WHEN** l'utilisateur ouvre un nouveau brouillon
- **THEN** la deuxième ligne de posting a le compte d'équilibrage par défaut pré-rempli

### Requirement: Montants et devises
Le système SHALL parser les montants en `Decimal` et n'accepter que l'euro : un montant sans devise
vaut EUR, et toute devise autre que `EUR` MUST être refusée par un message qui la nomme.

#### Scenario: Montant sans devise
- **WHEN** l'utilisateur saisit `12.50`
- **THEN** la devise est EUR

#### Scenario: Devise non gérée refusée
- **WHEN** l'utilisateur saisit `10 USD`
- **THEN** le brouillon est refusé avec un motif qui nomme la devise, et rien n'est écrit

### Requirement: Tags et liens
Le système SHALL extraire les tags depuis les symboles `#` et les liens depuis `^`.

#### Scenario: Saisie de tags
- **WHEN** le champ tags contient `#vacances #2026`
- **THEN** la transaction porte les tags `vacances` et `2026`

### Requirement: Autocomplétion

Le système SHALL proposer, sous le champ actif, les comptes ouverts à la date du brouillon (sinon du
jour) et les tiers triés par fréquence puis alphabétiquement. ↑ et ↓ MUST parcourir les suggestions
sans quitter le champ ; Tab ou Entrée MUST insérer la suggestion sélectionnée à la place du champ et
fermer la liste ; Échap MUST fermer la liste sans annuler le brouillon ni changer d'écran. Sans
suggestion, Tab et Entrée gardent leur comportement habituel.

#### Scenario: Compte fermé

- **WHEN** un compte est fermé à la date saisie
- **THEN** il n'est pas proposé

#### Scenario: Tiers par fréquence

- **WHEN** le champ Tiers contient une saisie partielle
- **THEN** les tiers dont le libellé la contient sont proposés, les plus fréquents d'abord

#### Scenario: Insertion d'une suggestion

- **WHEN** une suggestion est sélectionnée et l'utilisateur presse Tab ou Entrée
- **THEN** elle remplace le contenu du champ, le curseur se place en fin et la liste se ferme

#### Scenario: Fermeture par Échap

- **WHEN** l'utilisateur presse Échap alors que la liste est ouverte
- **THEN** la liste se ferme, le brouillon reste identique et l'écran ne change pas

#### Scenario: Compte d'un posting à la date du brouillon

- **WHEN** l'utilisateur saisit un compte dans un posting
- **THEN** seuls les comptes ouverts à la date du brouillon sont proposés

#### Scenario: Navigation dans la liste

- **WHEN** la liste est ouverte et l'utilisateur presse ↑ ou ↓
- **THEN** la sélection parcourt les suggestions sans changer de champ actif

### Requirement: Mode édition
Le système SHALL pré-remplir le brouillon depuis une ligne du journal, les postings élidés revenant
avec un montant vide, et enregistrer par remplacement de la transaction d'origine. Le formulaire
s'affiche en overlay dans l'onglet Journal, pas dans un onglet dédié.

#### Scenario: Enregistrer en édition
- **WHEN** l'utilisateur enregistre un brouillon issu du journal
- **THEN** une commande de modification est envoyée, jamais une suppression

#### Scenario: Ouverture en édition depuis le Journal
- **WHEN** l'utilisateur presse Entrée sur une ligne du Journal
- **THEN** l'overlay de saisie s'ouvre pré-rempli avec cette transaction

### Requirement: Refus conservant le brouillon
Le système SHALL conserver le brouillon lorsque l'écriture est refusée et afficher le motif.

#### Scenario: Compte fermé refusé par le writer
- **WHEN** la pré-vérification refuse l'écriture
- **THEN** le ledger est inchangé et le brouillon reste éditable

### Requirement: Saisie au clavier dans les champs texte
Le système SHALL router les caractères imprimables vers le champ texte actif avant les raccourcis de
l'écran. Le curseur MUST se déplacer d'un caractère Unicode à la fois avec ← et → et MUST rester sur une
frontière de caractère. Un champ à largeur maximale MUST tronquer son affichage sur une frontière de
caractère et compter sa largeur en colonnes, jamais en octets.

#### Scenario: Plus dans le libellé
- **WHEN** l'utilisateur tape `+` dans le champ Libellé
- **THEN** le caractère est inséré dans le libellé et aucun posting n'est ajouté

#### Scenario: Flèche droite
- **WHEN** le curseur est au début de « Courses » et l'utilisateur presse →
- **THEN** le curseur avance d'un caractère et le texte reste intact

#### Scenario: Caractère accentué à la limite de largeur
- **WHEN** la valeur d'un champ à largeur maximale dépasse cette largeur et qu'un caractère accentué chevauche la limite
- **THEN** l'affichage est coupé proprement avant ce caractère, sans panique

### Requirement: Fidélité de l'édition
Le système SHALL conserver, lors de l'édition d'une transaction depuis le journal, la devise de
chaque posting ainsi que son prix `@`, son coût `{}`, ses métadonnées et ses commentaires ; une
transaction dont un posting porte une devise autre que `EUR` MUST être refusée à l'édition avec un
motif qui la nomme, et un enregistrement sans modification MUST laisser le fichier identique octet
pour octet.

#### Scenario: Édition d'une transaction en devise
- **WHEN** l'utilisateur ouvre depuis le journal une transaction contenant `90 USD` puis l'enregistre
- **THEN** l'édition est refusée avec un motif qui nomme la devise, et le ledger reste inchangé

#### Scenario: Prix et coût conservés
- **WHEN** un posting porte un prix `@` ou un coût `{}`
- **THEN** l'enregistrement sans modification les réécrit à l'identique

#### Scenario: Métadonnées et commentaires conservés
- **WHEN** un posting porte une métadonnée (`idon: "2026-0001"`) ou un commentaire
- **THEN** l'enregistrement sans modification réécrit le posting avec cette métadonnée et ce commentaire

#### Scenario: Ligne modifiée sans héritage
- **WHEN** l'utilisateur change le compte ou le montant d'un posting annoté
- **THEN** le posting réécrit ne reprend ni le prix, ni le coût, ni les métadonnées, ni les commentaires d'origine
