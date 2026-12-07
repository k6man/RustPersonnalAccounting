# Tasks — arbitrer les devises : euro uniquement

## 1. Règle de saisie

- [x] 1.1 `Brouillon::erreurs` : refuser toute devise autre que `EUR`, ligne par ligne, avec un motif qui la nomme (« devise non gérée : USD »).
- [x] 1.2 Aucune exception : une transaction existante en devise étrangère ouverte depuis le journal produit un brouillon refusé, sans écriture.
- [x] 1.3 `parse_montant` inchangé : le refus est une règle de brouillon, pas une erreur de syntaxe.

## 2. Specs et documentation

- [x] 2.1 Delta `saisir-transaction` : `MODIFIED` de `Montants et devises` — euro obligatoire, devise autre que `EUR` refusée.
- [x] 2.2 Delta `saisir-transaction` : `MODIFIED` de `Fidélité de l'édition` recopiant la version de `preserver-metadonnees-postings` (métadonnées et commentaires), avec le scénario « Édition d'une transaction en devise » réécrit en refus — aucun scénario retiré.
- [x] 2.3 `README.md` : sans objet, la documentation utilisateur ne décrit pas de saisie multi-devises ; la règle est dite dans la spec et dans la doc du module `saisie`.
- [x] 2.4 Profil d'exemple `generic-usd-csv` (`currency = "USD"`) renommé `generic-alt-csv` en EUR : avec cette règle il ne pourrait plus rien écrire. `openspec/GAPS.md` n'a pas d'entrée multi-devises (l'écart vivait dans la revue).
- [x] 2.5 Mettre à jour les tests qui nommaient le profil (`rpa-core/tests/importer.rs`) et le tableau des fixtures (`fixtures/import/README.md`).

## 3. Tests

- [x] 3.1 `tests/saisie.rs` : `10 USD` est refusé avec un motif nommant `USD` (marqueur `// spec: saisir-transaction/Montants et devises/Devise non gérée refusée`).
- [x] 3.2 `tests/saisie.rs` : une transaction `90 USD` ouverte depuis le journal est refusée à l'enregistrement (marqueur `// spec: saisir-transaction/Fidélité de l'édition/Édition d'une transaction en devise`).
- [x] 3.3 Le test qui validait un aller-retour `90 USD` avec prix et coût est scindé : prix et coût sont désormais couverts en EUR, la devise étrangère en refus.

## 4. Vérification

- [x] 4.1 `cargo test -p rpa-gui --test saisie` vert.
- [x] 4.2 `just check` vert, traçabilité à jour (248 · 180 · 68, dette inchangée).
- [x] 4.3 `openspec validate --all --strict` sans erreur (14/14).

## Workflow follow-up

- Archiver **après** `preserver-metadonnees-postings` (même requirement modifié) — les deux sont prêts.
- Décider ensuite du sort d'un `importers.toml` utilisateur en devise étrangère : refus explicite au chargement des profils, ou documentation.
