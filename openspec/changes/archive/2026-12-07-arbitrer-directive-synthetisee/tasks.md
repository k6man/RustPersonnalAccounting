# Tasks — trancher le scénario « Directive synthétisée »

## 1. Spec

- [x] 1.1 Remplacer le requirement `Directives sourcées` par `Localisation des directives`
  (`REMOVED` + `ADDED`, seul moyen OpenSpec de retirer un scénario), avec le scénario
  `Index périmé après rechargement` et l'origine parser-only des directives (delta déjà rédigé).

## 2. Code et tests

- [x] 2.1 Vérifier qu'aucun commentaire de `snapshot.rs` ou `error.rs` ne promet encore une directive
  synthétisée ; corriger `CoreError::NoSource` pour décrire l'index sans directive.
- [x] 2.2 Ajouter dans `crates/rpa-core/tests/ouvrir_ledger.rs` un test qui demande la localisation
  d'un index hors du `Snapshot` chargé : erreur `NoSource(index)` (variante et index exacts).
- [x] 2.3 Dans le même test, vérifier qu'une écriture visant cet index échoue sans toucher au fichier
  (octets du ledger scratch identiques avant/après).

## 3. Traçabilité et documentation

- [x] 3.1 Poser `// spec: ouvrir-ledger/Localisation des directives/Index périmé après rechargement`
  sur le test.
- [x] 3.2 Régénérer `openspec/specs-tests-non-couverts.txt` : l'entrée `Directive synthétisée`
  disparaît (`Directives sourcées` n'existe plus) et `Localisation des directives/Index périmé après
  rechargement` n'y est plus (dette 38 → 37). Le commit de proposition ajoute temporairement cette
  dernière clé pour que `just check` reste vert avant que le test n'existe ; elle est retirée avec le
  marqueur.
- [x] 3.3 Déplacer l'écart `Directive synthétisée` de `openspec/GAPS.md` vers l'historique, décision
  et référence au change.

## 4. Vérification finale

- [x] 4.1 Lancer `just check` et vérifier qu'il est vert.
- [x] 4.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive arbitrer-directive-synthetisee` dans le dernier commit (code,
  tests, dette et GAPS ensemble), puis `openspec validate --all --strict`.
