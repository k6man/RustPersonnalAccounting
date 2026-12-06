# garantir-integrite-ecritures Specification

## Purpose
Garantie transversale : aucune action de l'utilisateur ne peut corrompre le ledger ni l'invalider, quelle que soit la voie d'écriture (saisie, budget, import).

## Requirements

### Requirement: Écriture canonique et chirurgicale
Le système SHALL produire les blocs via le formateur rustledger et ne modifier que la span concernée,
en préservant commentaires et mise en forme du reste du fichier. L'espacement produit MUST rester
canonique : une ligne vide entre deux blocs, un seul saut de ligne final. Si l'année du fichier mensuel
cible n'est couverte par aucun include de `main.beancount`, l'include MUST être ajouté par la même
mutation atomique, pour que l'écriture soit lue et validée au rechargement.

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

#### Scenario: Espacement canonique
- **WHEN** plusieurs transactions sont ajoutées successivement dans un même fichier
- **THEN** chaque bloc est séparé du suivant par exactement une ligne vide et le fichier se termine par un seul saut de ligne

#### Scenario: Include d'année formaté différemment
- **WHEN** `main.beancount` contient `include  "transactions/2026/*.beancount"  ; années` et qu'une transaction de 2026 est ajoutée
- **THEN** l'include existant est reconnu, aucun second include n'est ajouté et le ledger se recharge sans erreur de fichier dupliqué

#### Scenario: Include mensuel explicite
- **WHEN** `main.beancount` inclut `transactions/2026/01.beancount` et qu'une transaction du 2026-02-05 est ajoutée
- **THEN** `transactions/2026/02.beancount` est créé et un include qui le couvre est ajouté à `main.beancount`
- **AND** la transaction figure une seule fois dans le snapshot rechargé

### Requirement: Pré-vérification sur copie scratch
Le système SHALL jouer toute mutation sur une copie temporaire du ledger et refuser l'écriture si elle
introduit une erreur fatale nouvelle ; un diagnostic préexistant MUST NOT bloquer le ledger. Une cible
MAY être désignée par un chemin relatif au répertoire du ledger. La copie scratch MUST se limiter aux
fichiers nécessaires au chargement du ledger : elle MUST NOT copier `.git`, les caches internes ni les
pièces jointes, et MUST NOT suivre les liens symboliques.

#### Scenario: Écriture introduisant une erreur
- **WHEN** la transaction référence un compte fermé
- **THEN** l'écriture est refusée et le ledger réel reste inchangé

#### Scenario: Warning préexistant
- **WHEN** le ledger contient déjà un warning sans rapport
- **THEN** une écriture valide reste acceptée

#### Scenario: Erreur fatale préexistante
- **WHEN** le ledger contient déjà une erreur fatale sans rapport (par exemple une assertion de solde fausse) et qu'une transaction valide y est ajoutée
- **THEN** l'écriture est acceptée, la transaction figure dans le snapshot rechargé et le message d'erreur éventuel ne cite jamais le répertoire temporaire

#### Scenario: Ledger neuf ouvert par un chemin relatif
- **WHEN** un ledger sans répertoire `transactions/` est ouvert via un chemin relatif et qu'une transaction y est ajoutée
- **THEN** `transactions/AAAA/` est créé et la transaction figure dans le snapshot rechargé, sans refus « cible hors ledger »

#### Scenario: Répertoire du ledger volumineux
- **WHEN** le répertoire du ledger est un dépôt git comportant un historique volumineux et des pièces jointes
- **THEN** la pré-vérification ne copie ni `.git` ni les pièces jointes et ne suit aucun lien symbolique

### Requirement: Atomicité et revalidation
Le système SHALL écrire via fichier temporaire puis rename, revalider le ledger réel, et appliquer les
mutations multi-fichiers de façon tout-ou-rien. Une même cible MUST recevoir au plus un patch par
mutation : les patches d'une même cible sont fusionnés avant la pré-vérification, ou la mutation est
refusée ; aucun patch MUST écraser silencieusement un autre.

#### Scenario: Remplacement avec changement de date
- **WHEN** une transaction est modifiée vers une autre date
- **THEN** retrait et réinsertion triée sont appliqués en une seule mutation

#### Scenario: Deux patches sur le même fichier
- **WHEN** une mutation produit deux patches sur le même fichier (retrait d'une transaction de `main.beancount` et ajout de l'include de sa nouvelle année)
- **THEN** les deux effets sont réunis dans un seul patch de ce fichier
- **AND** l'ancienne transaction a disparu et la nouvelle figure une seule fois dans le snapshot rechargé

#### Scenario: Fichier refusé en cours de mutation
- **WHEN** une mutation touche deux fichiers et que l'un des répertoires cibles refuse l'écriture
- **THEN** l'écriture est refusée et aucun des deux fichiers n'est modifié sur disque
- **AND** la transaction reste dans son fichier d'origine et figure dans le snapshot rechargé

### Requirement: Verrou d'écriture
Le système SHALL prendre un verrou `.write.lock` pendant l'écriture, libéré même en cas de panic, et
considéré périmé après 120 s. La reprise d'un verrou périmé MUST être sûre : un seul processus peut le
retirer, et le verrou frais d'un autre processus MUST NOT être supprimé.

#### Scenario: Écritures concurrentes
- **WHEN** deux processus tentent d'écrire simultanément
- **THEN** le second attend le verrou ou échoue, sans écriture concurrente

#### Scenario: Reprise concurrente d'un verrou périmé
- **WHEN** deux processus constatent le même verrou périmé et tentent de le reprendre
- **THEN** un seul obtient la section critique et le verrou frais du premier n'est jamais supprimé par le second

### Requirement: Suppression par span
Le système SHALL supprimer une transaction par span exacte, après avoir vérifié que le bloc présent à
cette span est bien la transaction visée : si le fichier a changé depuis le chargement, l'opération
MUST être refusée par une erreur explicite, sans aucune modification. Elle SHALL normaliser les lignes
vides en excès. Une suppression qui vide un fichier MUST laisser ce fichier vide, sans le supprimer.

#### Scenario: Suppression
- **WHEN** une transaction est supprimée
- **THEN** seul son bloc disparaît et les triplets de lignes vides sont réduits à un

#### Scenario: Fichier modifié depuis le chargement
- **WHEN** des lignes ont été ajoutées ou retirées dans le fichier entre le chargement et la suppression d'une transaction
- **THEN** la suppression est refusée avec un message qui demande de recharger, et le fichier reste inchangé

#### Scenario: Dernière transaction d'un fichier
- **WHEN** la transaction supprimée est la seule d'un fichier inclus
- **THEN** le fichier reste présent et vide, le ledger se recharge sans erreur d'include introuvable

### Requirement: Writer pour allocations_epargnes.beancount
Le système SHALL fournir des écritures atomiques sur `allocations_epargnes.beancount` : ajout ou mise
à jour d'une ligne `custom "allocation"`, suppression d'une enveloppe, réécriture triée par (date, nom),
avec le même schéma scratch + pré-validation + rename + verrou que les autres writers. Si
`main.beancount` n'inclut pas ce fichier, l'include MUST être ajouté par la même mutation ; il MUST
être reconnu quel que soit son formatage et MUST NOT être dupliqué.

#### Scenario: Ajout ou mise à jour d'une allocation
- **WHEN** le caller demande `write_allocation(nom, montant)`
- **THEN** une ligne datée du jour est ajoutée en fin de fichier (tri préservé), le ledger est revalidé, l'ancien fichier est remplacé atomiquement

#### Scenario: Include ajouté à la première écriture
- **WHEN** `main.beancount` n'inclut pas `allocations_epargnes.beancount` et le caller demande `write_allocation(nom, montant)`
- **THEN** l'include est ajouté à `main.beancount` dans la même mutation atomique que la ligne, une seule fois (jamais dupliqué)
- **AND** le snapshot rechargé expose l'enveloppe écrite avec son montant

#### Scenario: Include déjà présent sous un autre formatage
- **WHEN** `main.beancount` contient `include  "allocations_epargnes.beancount"  ; allocations` et que le caller écrit une allocation
- **THEN** l'include est reconnu, aucun doublon n'est ajouté et le ledger se recharge sans erreur de fichier dupliqué

#### Scenario: Include dans un sous-répertoire
- **WHEN** `main.beancount` contient `include "epargne/allocations_epargnes.beancount"` et que le caller écrit une allocation
- **THEN** la ligne est écrite dans `epargne/allocations_epargnes.beancount`, aucun fichier n'est créé à la racine et le snapshot rechargé expose l'enveloppe

#### Scenario: Suppression physique d'une enveloppe
- **WHEN** le caller demande `remove_allocation(nom)`
- **THEN** toutes les lignes de cette enveloppe sont retirées, les autres enveloppes conservent leur dernière ligne, le fichier est réécrit trié, revalidé et remplacé atomiquement

#### Scenario: Enveloppe écrite à la main
- **WHEN** une ligne d'enveloppe a été écrite à la main avec un espacement différent (par exemple `custom  "allocation"   "Auto"   1200 EUR`) et que le caller demande sa suppression
- **THEN** la ligne est reconnue comme celle de l'enveloppe et retirée

#### Scenario: Échec de pré-validation
- **WHEN** la mutation produirait un fichier invalide (ex. syntaxe beancount)
- **THEN** l'écriture est refusée, le fichier original reste inchangé, l'erreur est renvoyée au caller

#### Scenario: Verrou concurrent
- **WHEN** une autre écriture tient le verrou `.write.lock`
- **THEN** l'opération attend ou échoue selon la politique existante, sans corruption
