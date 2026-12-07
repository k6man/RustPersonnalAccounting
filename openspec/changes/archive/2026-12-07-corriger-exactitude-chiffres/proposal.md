# Corriger l'exactitude des chiffres et de l'édition

## Why

La revue complète de la 0.2.2 a relevé des chiffres faux et des données perdues sur des chemins
nominaux, sans erreur de chargement (M5, M16, M20, B4) :

- éditer une transaction depuis le journal jette sa devise, ses prix et ses coûts : une transaction
  `90 USD` revient en EUR après validation, un posting `@ 1.10 EUR` perd son prix (M5) ;
- le taux d'épargne s'affiche à `0,0 %` sans revenu au lieu d'être omis, les parts de répartition
  sont tronquées (3 × 33,3 % affiche 99 %), et le solde prévisionnel du tableau de bord ajoute le
  dépassement au solde au lieu de le laisser hors calcul (M16) ;
- la détection de doublons d'import ignore le libellé et la devise, et changer de profil conserve
  la preview de l'ancien profil (M20) ;
- les neuf profils d'`importers.toml` visent cinq comptes absents du plan de comptes d'exemple :
  tout import échoue en `E1001` (B4).

Ces défauts passent `just check` : les tests ne couvrent que le cas nominal EUR d'un seul profil.

## What Changes

- `saisir-transaction` : nouveau requirement « Fidélité de l'édition » — devise, prix `@` et coût
  `{}` des postings conservés au pré-remplissage comme à l'écriture.
- `importer-releve` : « Détection des doublons » précisée (date, montant, libellé, devise) et
  nouveau requirement « Profils d'import cohérents avec le plan de comptes d'exemple ».
- `examples/ledger/accounts.beancount` : ouvrir les cinq comptes cibles manquants (B4).
- Import : changer de profil invalide la preview, les doublons et la sélection.
- Rapports / graphiques / tableau de bord : taux omis sans revenu, parts arrondies à 100 %, solde
  prévisionnel corrigé — aucun delta, la spec est déjà juste ; ce sont des bugs du code.
- Tests de non-régression pour chaque cas reproduit.

## Impact

- Specs : `saisir-transaction`, `importer-releve`.
- Code : `crates/rpa-gui/src/saisie.rs`, `views/{saisie,import,rapports,graphiques,dashboard}.rs`,
  `worker.rs` (doublons), `examples/ledger/accounts.beancount`.
- Pas d'API, pas de dépendance, pas de migration.
