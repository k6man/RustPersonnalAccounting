# Tasks — ouvrir les replis OFX

## 1. Plan de comptes

- [x] 1.1 Ouvrir `Expenses:Unknown` et `Income:Unknown` dans `examples/ledger/accounts.beancount`, sous une section technique commentée.
- [x] 1.2 Indiquer que ces noms sont imposés par le moteur OFX de `rledger` 0.25.
- [x] 1.3 Ajouter la note correspondante dans `examples/ledger/README.md`.

## 2. Tests

- [x] 2.1 Étendre `profils_import_ciblent_des_comptes_ouverts` aux deux comptes OFX.
- [x] 2.2 Étendre le test d'extraction avec une fixture OFX : la contrepartie produite est `Expenses:Unknown` et ce compte est ouvert.
- [x] 2.3 Vérifier que les six CSV produisent toujours `Expenses:Divers` / `Expenses:Subscriptions:Streaming`.

## 3. Vérification

- [x] 3.1 Lancer le test ciblé `cargo test -p rpa-gui --test gui_tui profils_import_ciblent_des_comptes_ouverts` et le voir vert.
- [x] 3.2 Lancer `cargo test -p rpa-core --test importer extraction_repli_et_categorie_marchande_sont_ouvertes` et le voir vert.
- [x] 3.3 Lancer `just check` et le voir vert.
- [x] 3.4 Lancer `openspec validate --all --strict` et vérifier zéro erreur.
- [x] 3.5 Vérifier que la dette reste à 68 et qu'aucun test E2E OFX n'est ajouté ici.

## Workflow follow-up

- Faire relire ce change avant toute implémentation.
- Après archivage, retirer l'écart OFX de `openspec/GAPS.md`.
- Débloquer les sections E2E OFX d'`eprouver-import-reel` seulement après `openspec archive ouvrir-replis-ofx`.
