# Proposition — débloquer l'import livré

## Why

Le change `eprouver-import-reel` est bloqué avant même d'écrire un test de bout
en bout : les neuf profils de `examples/ledger/importers.toml` ne déclarent ni
`default_expense` ni `default_income`. Le moteur retombe donc sur
`Expenses:Unknown` / `Income:Unknown`, absents du plan de comptes livré.

Les six profils CSV activent en plus `use_merchant_dict = true`. Le dictionnaire
intégré à `rledger` 0.25 produit 27 comptes de contrepartie
(`Expenses:Groceries`, `Expenses:Shopping`, etc.), dont aucun n'est ouvert. Même
avec des profils correctement ciblés, l'écriture échoue donc pour les lignes non
catégorisées comme pour les marchands reconnus.

## What Changes

- Ajouter à chacun des neuf profils :
  - `default_expense = "Expenses:Divers"` ;
  - `default_income = "Income:Autres"`.
- Ouvrir dans `examples/ledger/accounts.beancount` les **27 comptes du
  dictionnaire marchand** de `rledger` 0.25, dans une section technique
  explicitement rattachée à l'import CSV.
- Conserver `use_merchant_dict = true` : la correction ouvre les comptes
  produits, elle ne désactive pas la catégorisation automatique.
- Ne pas ouvrir `Expenses:Unknown` ni `Income:Unknown` : les replis explicites
  pointent vers des comptes français déjà présents.
- Mettre à jour le README du ledger d'exemple pour expliquer ces comptes
  techniques et la dépendance à la version de `rledger`.
- Étendre le test `profils_import_ciblent_des_comptes_ouverts` : il vérifie
  aussi les replis des neuf profils et les 27 comptes du dictionnaire.
- Ajouter un test d'extraction minimal avec `rledger extract` : une opération
  sans marchand produit `Expenses:Divers`, une opération `NETFLIX` produit
  `Expenses:Subscriptions:Streaming`, et les deux comptes sont ouverts.
- Modifier la spécification `importer-releve` pour que la cohérence couvre les
  comptes cibles, les replis effectifs et les comptes du dictionnaire marchand.
- Ne modifier ni le worker, ni le writer, ni les fixtures, ni le comportement
  d'import. `eprouver-import-reel` reprend après l'archivage de ce correctif.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `importer-releve` : le scénario « Profils livrés » exige désormais que les
  comptes cibles, les comptes de repli et les comptes du dictionnaire marchand
  soient tous ouverts dans le ledger d'exemple.

## Impact

- `examples/ledger/importers.toml` : deux options ajoutées à neuf profils.
- `examples/ledger/accounts.beancount` : 27 ouvertures techniques.
- `examples/ledger/README.md` : note sur ces comptes et la version de `rledger`.
- `crates/rpa-gui/tests/gui_tui.rs` : test de cohérence étendu.
- `openspec/specs/importer-releve/spec.md` : exigence modifiée via le delta.
- Aucun changement de code applicatif, de writer, de fixture ou de dette de
  traçabilité (68 scénarios).
- `eprouver-import-reel` reste en attente jusqu'à l'archivage de ce change.
