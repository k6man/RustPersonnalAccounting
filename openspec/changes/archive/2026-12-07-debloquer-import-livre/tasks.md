# Tasks — débloquer l'import livré

## 1. Replis des neuf profils

- [x] 1.1 Ajouter `default_expense = "Expenses:Divers"` et `default_income = "Income:Autres"` aux six profils CSV.
- [x] 1.2 Ajouter les mêmes options aux trois profils OFX.
- [x] 1.3 Vérifier avec `rledger extract --list-importers --config examples/ledger/importers.toml` que les neuf profils restent lisibles.

## 2. Comptes du dictionnaire marchand

- [x] 2.1 Ouvrir les 27 comptes du dictionnaire `rledger` 0.25 dans `examples/ledger/accounts.beancount`, sous une section technique commentée.
- [x] 2.2 Indiquer dans le commentaire que la liste dépend de `rledger` 0.25 et doit être réauditée à chaque montée de version.
- [x] 2.3 Ne pas ajouter `Expenses:Unknown` ni `Income:Unknown`.
- [x] 2.4 Conserver `use_merchant_dict = true` sur les six profils CSV.
- [x] 2.5 Ajouter une note dans `examples/ledger/README.md` sur les comptes techniques et leur rôle.

## 3. Test et spécification

- [x] 3.1 Étendre `profils_import_ciblent_des_comptes_ouverts` pour vérifier les deux replis de chaque profil.
- [x] 3.2 Vérifier dans ce test l'ouverture de `Expenses:Divers`, `Income:Autres` et des 27 comptes du dictionnaire.
- [x] 3.3 Conserver le marqueur `// spec: importer-releve/Profils d'import cohérents avec le plan de comptes d'exemple/Profils livrés`.
- [x] 3.4 Vérifier que le delta `importer-releve` modifie l'exigence existante sans ajouter de scénario.
- [x] 3.5 Ajouter `extraction_repli_et_categorie_marchande_sont_ouvertes` dans `crates/rpa-core/tests/importer.rs` : repli `Expenses:Divers`, catégorie `NETFLIX` et comptes ouverts.

## 4. Vérification

- [x] 4.1 Lancer le test ciblé `cargo test -p rpa-gui --test gui_tui profils_import_ciblent_des_comptes_ouverts` et le voir vert.
- [x] 4.2 Lancer `rledger extract --list-importers --config examples/ledger/importers.toml` et vérifier les neuf profils.
- [x] 4.3 Lancer `just check` et le voir vert.
- [x] 4.4 Lancer `openspec validate --all --strict` et vérifier zéro erreur.
- [x] 4.5 Vérifier que la dette reste à 68 et qu'aucun test de bout en bout n'a été ajouté ici.

## Workflow follow-up

- Faire relire ce change avant toute implémentation.
- Après archivage, retirer l'écart correspondant de `openspec/GAPS.md`.
- Débloquer `eprouver-import-reel` seulement après `openspec archive debloquer-import-livre`.
- Archiver ce change dans son dernier commit, puis revalider.
