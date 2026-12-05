# Spec Delta

## MODIFIED Requirements

### Requirement: Import de relevé

Le système SHALL transformer un relevé CSV ou OFX en brouillons de transactions proposés à
l'utilisateur, sans rien écrire avant validation explicite ; chaque brouillon MUST pouvoir être
accepté, corrigé (libellé et compte de contrepartie) ou ignoré. Un posting sans montant produit par
l'extraction MUST être conservé comme posting de contrepartie, et une en-tête portant un tiers et un
libellé MUST restituer les deux champs sans guillemets parasites.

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

## ADDED Requirements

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

#### Scenario: Sélection stable après défilement

- **WHEN** l'utilisateur fait défiler la preview puis inclut, corrige ou ignore une ligne
- **THEN** l'action porte sur la ligne surlignée à l'écran

#### Scenario: Aucun profil disponible

- **WHEN** aucun profil n'est chargé et l'utilisateur choisit un relevé
- **THEN** l'import est refusé avec un message explicite et l'écran reste utilisable
