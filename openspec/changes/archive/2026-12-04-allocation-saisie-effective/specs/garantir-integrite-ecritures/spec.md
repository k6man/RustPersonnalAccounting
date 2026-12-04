# Spec Delta

## MODIFIED Requirements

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
