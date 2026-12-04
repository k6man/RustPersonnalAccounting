# garantir-integrite-ecritures Specification

## Purpose
Garantie transversale : aucune action de l'utilisateur ne peut corrompre le ledger ni l'invalider, quelle que soit la voie d'écriture (saisie, budget, import).

## Requirements

### Requirement: Écriture canonique et chirurgicale
Le système SHALL produire les blocs via le formateur rustledger et modifier uniquement la span exacte
concernée, en préservant commentaires et mise en forme du reste du fichier ; si l'année du fichier
mensuel cible n'est couverte par aucun include de `main.beancount`, l'include de l'année MUST être
ajouté par la même mutation atomique, pour que l'écriture soit lue et validée au rechargement.

#### Scenario: Ajout d'une transaction
- **WHEN** une transaction datée du 2026-03-26 est ajoutée
- **THEN** elle est insérée dans `transactions/2026/03.beancount`, avant la première ligne de date strictement supérieure

#### Scenario: Fichier mensuel inexistant
- **WHEN** le fichier mensuel cible n'existe pas et que son année est déjà couverte par un include
- **THEN** il est créé avec un en-tête et `main.beancount` n'est pas modifié

#### Scenario: Année non incluse
- **WHEN** une transaction est écrite dans une année que les globs de `main.beancount` ne couvrent pas
- **THEN** `include "transactions/AAAA/*.beancount"` est ajouté à `main.beancount`, trié parmi les includes d'années de transactions, une seule fois, dans la même mutation atomique que le fichier mensuel
- **AND** la transaction écrite figure dans le snapshot rechargé

### Requirement: Pré-vérification sur copie scratch
Le système SHALL jouer toute mutation sur une copie temporaire du ledger et refuser l'écriture si elle
introduit une erreur fatale nouvelle ; un diagnostic préexistant MUST NOT bloquer le ledger.

#### Scenario: Écriture introduisant une erreur
- **WHEN** la transaction référence un compte fermé
- **THEN** l'écriture est refusée et le ledger réel reste inchangé

#### Scenario: Warning préexistant
- **WHEN** le ledger contient déjà un warning sans rapport
- **THEN** une écriture valide reste acceptée

### Requirement: Atomicité et revalidation
Le système SHALL écrire via fichier temporaire puis rename, revalider le ledger réel, et appliquer les
mutations multi-fichiers de façon tout-ou-rien.

#### Scenario: Remplacement avec changement de date
- **WHEN** une transaction est modifiée vers une autre date
- **THEN** retrait et réinsertion triée sont appliqués en une seule mutation

### Requirement: Verrou d'écriture
Le système SHALL prendre un verrou `.write.lock` pendant l'écriture, libéré même en cas de panic, et
considéré périmé après 120 s.

#### Scenario: Écritures concurrentes
- **WHEN** deux processus tentent d'écrire simultanément
- **THEN** le second attend le verrou ou échoue, sans écriture concurrente

### Requirement: Suppression par span
Le système SHALL supprimer une transaction par span exacte et normaliser les lignes vides en excès.

#### Scenario: Suppression
- **WHEN** une transaction est supprimée
- **THEN** seul son bloc disparaît et les triplets de lignes vides sont réduits à un

### Requirement: Writer pour allocations_epargnes.beancount
Le système SHALL fournir des opérations d'écriture atomiques sur `allocations_epargnes.beancount` : ajout/mise à jour d'une ligne `custom "allocation"`, suppression physique d'une enveloppe, réécriture complète triée par (date, nom), suivant le même schéma scratch + pré-validation + rename + verrou que les autres writers ; si `main.beancount` n'inclut pas ce fichier, l'include MUST être ajouté par la même mutation afin que l'écriture soit lisible au rechargement.

#### Scenario: Ajout ou mise à jour d'une allocation
- **WHEN** le caller demande `write_allocation(nom, montant)`
- **THEN** une ligne datée du jour est ajoutée en fin de fichier (tri préservé), le ledger est revalidé, l'ancien fichier est remplacé atomiquement

#### Scenario: Include ajouté à la première écriture
- **WHEN** `main.beancount` n'inclut pas `allocations_epargnes.beancount` et le caller demande `write_allocation(nom, montant)`
- **THEN** l'include est ajouté à `main.beancount` dans la même mutation atomique que la ligne, une seule fois (jamais dupliqué)
- **AND** le snapshot rechargé expose l'enveloppe écrite avec son montant

#### Scenario: Suppression physique d'une enveloppe
- **WHEN** le caller demande `remove_allocation(nom)`
- **THEN** toutes les lignes de cette enveloppe sont retirées, les autres enveloppes conservent leur dernière ligne, le fichier est réécrit trié, revalidé et remplacé atomiquement

#### Scenario: Échec de pré-validation
- **WHEN** la mutation produirait un fichier invalide (ex. syntaxe beancount)
- **THEN** l'écriture est refusée, le fichier original reste inchangé, l'erreur est renvoyée au caller

#### Scenario: Verrou concurrent
- **WHEN** une autre écriture tient le verrou `.write.lock`
- **THEN** l'opération attend ou échoue selon la politique existante, sans corruption
