# Proposition — ouvrir les replis OFX

## Why

Le test d'extraction d'`eprouver-import-reel` révèle que les trois profils
`type = "ofx"` ignorent `default_expense` et `default_income`. Leur sortie réelle
reste :

```text
  Assets:BNP:CompteCourant  -12.58 EUR
  Expenses:Unknown
```

`Expenses:Unknown` et `Income:Unknown` ne sont pas ouverts dans
`examples/ledger/accounts.beancount`. L'écriture E2E OFX est donc refusée, et
`eprouver-import-reel` reste bloqué après avoir couvert les CSV.

## What Changes

- Ouvrir dans `examples/ledger/accounts.beancount` les deux comptes de repli
  hardcodés du moteur OFX : `Expenses:Unknown` et `Income:Unknown`.
- Les placer dans une section technique commentée, à côté des comptes du
  dictionnaire marchand, en indiquant qu'ils viennent du moteur OFX de
  `rledger` 0.25 et non d'un choix du foyer.
- Mettre à jour `examples/ledger/README.md`.
- Étendre le test de cohérence des profils aux deux comptes OFX.
- Ajouter une assertion d'extraction OFX : `NETFLIX` ou une opération sans
  marchand doit produire `Expenses:Unknown`, et ce compte doit être ouvert.
- Ne modifier ni les profils, ni le worker, ni le writer, ni le comportement
  d'import.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : l'exigence `importer-releve` demande déjà que chaque compte de repli
effectif soit ouvert. Ce correctif rend la configuration livrée conforme.

## Impact

- `examples/ledger/accounts.beancount` : deux ouvertures techniques.
- `examples/ledger/README.md` : note sur les replis OFX.
- `crates/rpa-gui/tests/gui_tui.rs` et `crates/rpa-core/tests/importer.rs` :
  assertions étendues.
- `eprouver-import-reel` pourra alors reprendre ses tests E2E OFX.
- Aucun changement de code applicatif ni de dette (68).
