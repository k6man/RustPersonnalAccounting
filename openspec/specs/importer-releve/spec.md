# importer-releve Specification

## Purpose

Gérer l'import de relevés bancaires (CSV/OFX) vers le ledger : extraction des transactions, détection des doublons, prévisualisation et écriture validée via les writers standards. Inclut la configuration d'un profil d'import par défaut pour l'utilisateur.

## Requirements

### Requirement: Import de relevé

Le système SHALL transformer un relevé CSV ou OFX en brouillons de transactions proposés à
l'utilisateur, sans rien écrire avant validation explicite ; chaque brouillon MUST pouvoir être
accepté, corrigé (libellé et contrepartie) ou ignoré. Un posting sans montant MUST être conservé
comme posting de contrepartie, et une en-tête portant un tiers et un libellé MUST restituer les deux
champs sans les guillemets qui les délimitent, un guillemet du relevé étant conservé.

#### Scenario: Relevé valide

- **WHEN** l'utilisateur importe un relevé
- **THEN** chaque ligne devient un brouillon à accepter, corriger ou ignorer

#### Scenario: Correction du compte de contrepartie

- **WHEN** l'utilisateur corrige le compte de contrepartie d'un brouillon puis confirme l'écriture
- **THEN** la transaction écrite porte le compte saisi et la ligne non corrigée conserve le compte proposé par le profil

#### Scenario: Posting élidé de la contrepartie

- **WHEN** l'extraction produit une transaction dont le second posting n'a pas de montant
- **THEN** le brouillon conserve ce posting comme contrepartie, l'affiche dans la colonne « Contrepartie » et reste équilibré pour l'écriture

#### Scenario: Tiers et libellé séparés

- **WHEN** l'extraction produit une en-tête avec une chaîne de tiers puis une chaîne de libellé
- **THEN** le tiers et le libellé du brouillon correspondent aux deux chaînes, sans guillemets résiduels

#### Scenario: Guillemet dans le nom du marchand

- **WHEN** l'extraction produit une en-tête dont le nom de marchand contient un guillemet, échappé par le moteur d'extraction
- **THEN** le tiers et le libellé du brouillon portent ce guillemet sans barre oblique résiduelle, un `^` présent dans le libellé reste du texte, et le lien `^ofx-…` qui suit les chaînes reste un lien

### Requirement: Détection des doublons

Le système SHALL signaler tout brouillon dont la date, le montant, la devise et le libellé correspondent à une transaction existante du ledger. Un brouillon portant un lien OFX (FITID) MUST être jugé sur ce seul lien : doublon si le FITID existe déjà dans le ledger, jamais doublon sinon, même à libellé et montant identiques.

#### Scenario: Réimport du même relevé

- **WHEN** un relevé déjà importé est réimporté
- **THEN** les lignes déjà présentes sont marquées comme doublons et décochées par défaut

#### Scenario: Deux achats identiques le même jour

- **WHEN** deux transactions du même jour partagent le compte et le montant mais pas le libellé
- **THEN** aucune des deux n'est marquée comme doublon

#### Scenario: Libellé réécrit par la banque

- **WHEN** un relevé réimporté porte le même FITID qu'une transaction existante mais un libellé différent
- **THEN** le brouillon est marqué comme doublon et décoché par défaut

#### Scenario: Deux achats identiques avec des FITID distincts

- **WHEN** deux lignes du même relevé partagent date, compte, montant et libellé, portent des FITID différents, et qu'aucun des deux FITID n'existe dans le ledger
- **THEN** aucune des deux n'est marquée comme doublon

### Requirement: Écriture par le chemin standard
Le système SHALL écrire les transactions acceptées via les writers de garantir-integrite-ecritures, avec
pré-vérification, atomicité et revalidation.

#### Scenario: Ligne refusée par la pré-vérification
- **WHEN** une transaction acceptée référence un compte fermé
- **THEN** elle est refusée, le ledger reste inchangé et le motif est affiché

### Requirement: Profil d'import par défaut configurable
Le système SHALL permettre à l'utilisateur de définir un profil d'import par défaut dans les préférences applicatives, qui sera pré-sélectionné à l'ouverture de l'écran Import s'il existe parmi les profils chargés.

#### Scenario: Profil par défaut présent dans la liste
- **WHEN** l'utilisateur ouvre l'écran Import et un `profil_import_defaut` est configuré et correspond à un profil chargé
- **THEN** ce profil est sélectionné automatiquement (index correspondant)

#### Scenario: Profil par défaut absent de la liste
- **WHEN** l'utilisateur ouvre l'écran Import et un `profil_import_defaut` est configuré mais ne correspond à aucun profil chargé
- **THEN** le premier profil de la liste est sélectionné (comportement actuel conservé)

#### Scenario: Aucun profil par défaut configuré
- **WHEN** l'utilisateur ouvre l'écran Import et aucun `profil_import_defaut` n'est configuré
- **THEN** le premier profil de la liste est sélectionné (comportement actuel conservé)

### Requirement: Choix du fichier à importer

Le système SHALL proposer le choix du relevé dans un explorateur de fichiers intégré à l'écran
Import : navigation au clavier, dossier courant affiché, sans fenêtre native ni sortie du
terminal. Un dossier MUST être parcouru, jamais retenu comme relevé, et Échap MUST refermer
l'explorateur sans modifier l'import en cours.

#### Scenario: Sélection d'un relevé

- **WHEN** l'utilisateur ouvre l'explorateur de l'écran Import, sélectionne un fichier et appuie sur Entrée
- **THEN** ce fichier devient la source de l'import, l'explorateur se referme et l'extraction des transactions est demandée pour ce fichier

#### Scenario: Entrée sur un dossier

- **WHEN** la sélection porte sur un dossier et l'utilisateur appuie sur Entrée
- **THEN** l'explorateur descend dans ce dossier sans retenir de fichier source

#### Scenario: Annulation de l'explorateur

- **WHEN** l'utilisateur appuie sur Échap dans l'explorateur
- **THEN** aucun fichier n'est choisi, la preview et le message d'import restent inchangés

### Requirement: Configuration d'import typée

Le système SHALL charger un `importers.toml` dont les options sont des chaînes, des booléens, des
nombres ou des listes, sans perdre les profils valides ; une configuration illisible MUST être
signalée à l'utilisateur (profil et motif) au lieu d'une liste de profils vide sans explication ; le
fichier d'exemple livré MUST être accepté par le moteur d'extraction épinglé.

#### Scenario: Options booléennes et numériques

- **WHEN** un profil déclare `skip_rows = 0`, `skip_header = false` et `mappings = []`
- **THEN** le profil est chargé avec ses options et reste sélectionnable dans l'écran Import

#### Scenario: Configuration illisible

- **WHEN** `importers.toml` contient une erreur de syntaxe ou un type invalide
- **THEN** l'écran Import affiche le motif de l'erreur au lieu de présenter aucun profil sans explication

#### Scenario: Fichier d'exemple accepté par le moteur

- **WHEN** `rledger extract` lit `examples/ledger/importers.toml`
- **THEN** les neuf profils de l'exemple sont listés par le moteur, sans erreur de type ni champ inconnu

### Requirement: État de l'écran Import

Le système SHALL rendre l'écran Import utilisable après tout résultat d'extraction ou d'écriture —
succès, refus ou échec — en quittant l'état de chargement et en affichant le motif dans le panneau de
l'écran ; la sélection de la preview MUST rester alignée sur les lignes affichées quel que soit le
défilement, et un import sans profil disponible MUST être refusé avec un message plutôt que laisser
l'écran en chargement.

#### Scenario: Refus d'extraction affiché

- **WHEN** l'extraction est refusée (moteur absent, relevé non reconnu, aucun profil)
- **THEN** l'onglet Import quitte l'état de chargement, affiche le motif et accepte un nouvel import sans passer par Échap

#### Scenario: Échec d'écriture affiché

- **WHEN** l'écriture des brouillons échoue
- **THEN** l'onglet Import quitte l'état de chargement, affiche le motif et conserve la preview

#### Scenario: Écriture réussie

- **WHEN** l'écriture des brouillons réussit
- **THEN** un retour sur l'onglet Import montre un écran prêt pour un nouvel import, jamais un chargement permanent ni le message « import annulé »

#### Scenario: Sélection stable après défilement

- **WHEN** l'utilisateur fait défiler la preview puis inclut, corrige ou ignore une ligne
- **THEN** l'action porte sur la ligne surlignée à l'écran

#### Scenario: Aucun profil disponible

- **WHEN** aucun profil n'est chargé et l'utilisateur choisit un relevé
- **THEN** l'import est refusé avec un message explicite et l'écran reste utilisable

### Requirement: Profils d'import cohérents avec le plan de comptes d'exemple
Le système SHALL fournir des profils d'import dont chaque compte cible, chaque compte de repli
effectif et chaque compte du dictionnaire marchand susceptible d'être produit sont ouverts dans le
ledger d'exemple, afin que l'import du bac à sable aboutisse.

#### Scenario: Profils livrés
- **WHEN** `examples/ledger/importers.toml` est chargé avec `examples/ledger/accounts.beancount`
- **THEN** chaque `account` cible des neuf profils, chaque `default_expense`/`default_income` et chaque compte du dictionnaire marchand activé figurent parmi les comptes ouverts

### Requirement: Liens du relevé conservés

Le système SHALL conserver les liens portés par l'en-tête d'une transaction extraite (`^ofx-…`,
identifiant FITID du relevé OFX) dans le brouillon puis dans la transaction écrite ; un lien MUST
NOT être absorbé par le tiers ni par le libellé.

#### Scenario: Lien OFX conservé à l'écriture

- **WHEN** l'extraction produit une transaction portant un lien `^ofx-…`
- **THEN** le brouillon porte ce lien, le libellé reste inchangé et la transaction écrite dans le ledger conserve le lien
