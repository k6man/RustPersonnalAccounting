# Proposal

## Why

Le foyer veut distinguer l'épargne bloquée (PEE, assurance vie) de l'épargne disponible (Livret A, LDD) et, sur cette dernière, définir des enveloppes d'allocations (vacances, auto, travaux, études) avec suivi prévisionnel vs réel. Aujourd'hui l'appli ne gère que Livret A/LDD comme épargne non bloquée sans notion d'allocations, et n'a pas de place pour l'épargne bloquée.

## What Changes

- **Nouveau type de comptes** : `Assets:Epargne:Bloque:*` (PEE, AssuranceVie) — affichés séparément dans le patrimoine.
- **Nouveau fichier ledger** : `allocations_epargnes.beancount` (inclus dans `main.beancount`) avec directives `custom "allocation" "Nom" montant` — historique daté, dernière valeur fait foi.
- **Nouvel onglet TUI** : "Épargne / Allocations" (Ctrl+9 / F9) — visualise épargne dispo, total alloué, non alloué, épargne bloquée ; édition inline des enveloppes (Enter → saisie montant).
- **Enveloppes dynamiques** : l'utilisateur crée/supprime des enveloppes depuis l'UI (ajoute/supprime lignes dans `allocations_epargnes.beancount`).
- **Writers atomiques** : ajout/modification/suppression d'enveloppes via le chemin d'écriture existant (scratch + pré-validation + rename).

## Capabilities

### New Capabilities

- `epargne-allocations`: Gestion des enveloppes d'allocations sur l'épargne non bloquée (lecture/écriture `allocations_epargnes.beancount`, calculs dispo/alloué/non-alloué, UI onglet dédié).

### Modified Capabilities

- `consulter-tableau-de-bord`: Ajout de l'onglet "Épargne / Allocations" dans la navigation (Ctrl+9/F9) et du raccourci dans la barre d'onglets.
- `ouvrir-ledger`: Prise en charge du fichier `allocations_epargnes.beancount` (include dans `main.beancount`, lecture des directives `custom "allocation"`).
- `garantir-integrite-ecritures`: Nouveau writer pour `allocations_epargnes.beancount` (append/replace/remove lignes allocation, même schéma transactionnel que budget).

## Impact

- **Crates touchées** : `household-core` (nouveau parser/writer allocations, résolution ledger), `household-gui` (nouvel onglet, viewmodel, view, raccourcis, worker commands), `household-budget` (aucun — pas d'intégration budget mensuel).
- **Format ledger** : nouveau fichier `allocations_epargnes.beancount` + include dans `main.beancount`.
- **Comptes** : nouvelle branche `Assets:Epargne:Bloque:*` dans le plan de comptes exemple.
- **Tests** : nouveaux tests d'intégration (parser allocations, calculs, UI onglet, writers).