# Proposal

## Why

Deux comportements de `household-cli` contredisent le reste de la chaîne de validation :

- `check` compte les **avertissements** comme des erreurs (`bin/household-cli.rs:63-80`) : un ledger
  dont un compte est fermé avec un solde résiduel (avertissement `E1004`) sort en **exit 1**, alors
  que `rledger check` affiche « ✓ No errors found » et que le writer tolère déjà les avertissements
  préexistants. Comme ce binaire est le **repli du hook pre-commit** quand `rledger` est absent,
  un ledger valide se retrouve impossible à commiter.
- `balances` traite systématiquement le premier argument comme le chemin du ledger
  (`bin/household-cli.rs:33-36`) : `balances --date=2026-01-01` tente de charger un fichier nommé
  `--date=2026-01-01` et échoue.

## What Changes

- `check` ne prend en compte que la sévérité **erreur** pour le code de sortie ; les avertissements
  sont affichés mais laissent le code à 0. Une erreur fatale (y compris chargement) garde le code 1.
- Les arguments de `balances` sont analysés indépendamment de leur ordre : le chemin (positionnel,
  optionnel) et `--date=AAAA-MM-JJ` peuvent être donnés dans n'importe quel ordre ; une option
  inconnue ou une date invalide produit le code d'usage 2.
- Le hook `githooks/pre-commit` retrouve le comportement attendu : il refuse une erreur fatale, pas
  un avertissement.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `valider-et-versionner` : « Commande check » (sévérités et code de sortie), « Commande balances »
  (analyse des arguments), « Hook pre-commit » (avertissements non bloquants).

## Impact

- **Crates touchées** : `household-core` (`bin/household-cli.rs`), tests du binaire ; aucun
  changement de `githooks/pre-commit` n'est nécessaire (il relaie déjà le code de sortie).
- **Format ledger** : aucun changement.
- **Compatibilité** : les scripts qui utilisaient le code 1 comme signal « avertissement présent »
  doivent lire la sortie standard ; le comportement s'aligne sur `rledger check`.
