# Tasks — arbitrer les devises : euro uniquement

## 1. Règle de saisie

- [ ] 1.1 `Brouillon::erreurs` : refuser toute devise autre que `EUR`, ligne par ligne, avec un motif qui la nomme.
- [ ] 1.2 Aucune exception : une transaction existante en devise étrangère ouverte depuis le journal produit un brouillon refusé, sans écriture.
- [ ] 1.3 `parse_montant` inchangé : le refus est une règle de brouillon, pas une erreur de syntaxe.

## 2. Specs et documentation

- [ ] 2.1 Delta `saisir-transaction` : `MODIFIED` de `Montants et devises` — euro obligatoire, devise autre que `EUR` refusée.
- [ ] 2.2 Delta `saisir-transaction` : `MODIFIED` de `Fidélité de l'édition` recopiant la version de `preserver-metadonnees-postings` (métadonnées et commentaires), avec le scénario « Édition d'une transaction en devise » remplacé par « Transaction étrangère refusée à l'édition ».
- [ ] 2.3 `README.md` : l'écran Saisie n'accepte que l'euro ; une transaction étrangère se consulte mais ne s'édite pas.
- [ ] 2.4 `openspec/GAPS.md` : l'écart multi-devises passe en historique, avec le hors périmètre (profils non-EUR, conversion).

## 3. Tests

- [ ] 3.1 `tests/saisie.rs` : `10 USD` est refusé avec un motif nommant `USD` (marqueur `// spec: saisir-transaction/Montants et devises/Devise non gérée refusée`).
- [ ] 3.2 `tests/saisie.rs` : une transaction `90 USD` ouverte depuis le journal est refusée à l'enregistrement, ledger inchangé (marqueur `// spec: saisir-transaction/Fidélité de l'édition/Transaction étrangère refusée à l'édition`).
- [ ] 3.3 Les tests existants qui saisissaient `10 USD` comme cas nominal deviennent des tests de refus, pas des tests supprimés ; les marqueurs du scénario supprimé sont retirés.

## 4. Vérification

- [ ] 4.1 `cargo test -p rpa-gui --test saisie` vert.
- [ ] 4.2 `just check` vert, traçabilité à jour (scénarios ajoutés couverts, scénario supprimé sans marqueur orphelin).
- [ ] 4.3 `openspec validate --all --strict` sans erreur.

## Workflow follow-up

- Archiver **après** `preserver-metadonnees-postings` (même requirement modifié).
- Décider ensuite du sort des profils d'import non-EUR (aucun dans les neuf livrés) : refus explicite ou simple documentation.
