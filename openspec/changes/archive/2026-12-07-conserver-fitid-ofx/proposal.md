# Proposition — conserver les FITID OFX

## Why

`rledger extract` écrit le FITID d'un relevé OFX en lien sur l'en-tête de la
transaction :

```beancount
2026-04-14 * "BOULANGERIE" "BOULANGERIE - CB BOULANGERIE" ^ofx-CM-20260414-1
```

Le parseur de la preview (`parser_ligne_entete`) ne lit que les chaînes entre
guillemets : le lien est ignoré, `TransactionImportee.liens` reste vide, et la
transaction écrite perd l'identifiant du relevé. L'écart est ouvert dans
`openspec/GAPS.md` (« FITID OFX non vérifiés ») depuis l'archive
`eprouver-import-reel`, dont la tâche 3.3 revendique la vérification des FITID.

Conserver le FITID est la décision retenue : c'est le seul identifiant stable
fourni par la banque, il permet de rapprocher un relevé de son écriture et de
retrouver l'origine d'une ligne. Le perdre rend ce rapprochement impossible une
fois l'import terminé.

## What Changes

- Lire les liens `^…` de la ligne d'en-tête de la sortie d'extraction (hors
  chaînes entre guillemets) et les porter dans `TransactionImportee.liens`.
- Les écrire avec le reste du brouillon : la transaction du ledger porte
  `^ofx-…`, comme les liens saisis à la main dans l'écran Saisie.
- Ne rien changer d'autre : ni les tags (l'extraction n'en produit pas), ni la
  détection des doublons (elle reste fondée sur date, compte, montant, devise et
  libellé), ni les profils livrés, ni les writers.
- Ajouter le test unitaire du parseur et l'assertion de bout en bout : après
  l'import, le fichier mensuel contient `^ofx-…` pour chaque ligne OFX.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `importer-releve` : nouvelle exigence « Liens du relevé conservés », avec son
  scénario ; « Import de relevé » reste inchangée.

## Impact

- `crates/rpa-gui/src/worker.rs` : `parser_ligne_entete` renvoie une en-tête
  typée (`Entete`) qui porte les liens ; `parser_sortie_beancount` les transmet.
- `crates/rpa-gui/tests/import_gui.rs` : test du parseur et du brouillon.
- `crates/rpa-gui/tests/import_reel.rs` : liens attendus par opération OFX et
  vérification du fichier mensuel écrit.
- `openspec/GAPS.md` : l'écart FITID passe en historique.
- Format du ledger écrit : les transactions issues d'un OFX portent désormais un
  lien `^ofx-…`. Aucun writer n'est modifié ; les liens étaient déjà acceptés
  (écran Saisie, `garantir-integrite-ecritures`).
