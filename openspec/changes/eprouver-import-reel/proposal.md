# Proposition — éprouver l'import avec des relevés réels

## Why

Les scénarios d'`importer-releve` sont marqués, mais le chemin réel n'est jamais
joué de bout en bout : les tests du parseur partent d'une sortie Beancount
écrite à la main, les tests de configuration vérifient seulement la lecture des
profils, et aucun fichier CSV ou OFX n'existe dans le dépôt. Une régression dans
les options de profil, la sortie du `rledger` épinglé, le parseur ou l'écriture
peut donc passer `just check`.

La vérification préalable des **neuf profils livrés** avait révélé un blocage :
aucun ne déclarait `default_expense` ni `default_income`, et les 27 comptes de
contrepartie du dictionnaire marchand (`Expenses:Groceries`,
`Expenses:Shopping`, etc.) n'étaient pas ouverts. Le correctif
`debloquer-import-livre` est archivé : les replis pointent vers
`Expenses:Divers` / `Income:Autres` et les comptes du dictionnaire sont ouverts.

## What Changes

- Ajouter des fixtures **fictives et anonymisées** pour les **neuf profils
  livrés** dans `crates/rpa-gui/tests/fixtures/import/` :
  - 6 CSV : Crédit Mutuel, Boursorama, LCL, BNP débit/crédit, générique EUR,
    générique USD ;
  - 3 OFX : Crédit Mutuel, Boursorama, BNP ;
  - un README qui rappelle le caractère synthétique des données.
- Utiliser **`examples/ledger/importers.toml` tel quel** : le scratch conserve
  la configuration livrée, sans profil de test ni comptes de repli substituts.
- Ajouter d'abord une **sonde d'extraction sans écriture** : lancer le profil
  livré sur sa fixture, parser la preview et comparer chaque compte de posting
  aux comptes ouverts du ledger d'exemple. La sonde documente les comptes
  manquants par profil.
- Si un compte de contrepartie manque, **arrêter le change** : consigner le
  profil, le compte et le fichier concerné. Le correctif correspondant est
  `debloquer-import-livre` (replis explicites et ouverture des comptes du
  dictionnaire marchand). Ne pas contourner le blocage avec une configuration
  de test.
- Une fois `debloquer-import-livre` implémenté et archivé, ajouter
  `crates/rpa-gui/tests/import_reel.rs` : `Command::Importer` →
  `LoadOutcome::Importe` → `Command::ImporterEcrire` → rechargement du ledger
  scratch, pour les neuf profils, avec vérification des dates, libellés,
  montants, devises, contreparties et fichiers mensuels.
- Réimporter un relevé après écriture pour vérifier le marquage local des
  doublons.
- Ne modifier aucun comportement, aucune spec, aucun profil livré et aucun
  writer dans ce change.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : ce change n'ajoute que des fixtures, une sonde et, après levée du
blocage, des tests. `.openspec.yaml` porte `skip_specs: true`.

## Impact

- `crates/rpa-gui/tests/fixtures/import/` (9 relevés, README).
- `crates/rpa-gui/tests/import_reel.rs` (nouveau, conditionnel).
- Aucun changement dans `crates/rpa-gui/src/`, `rpa-core`, les writers, les
  specs, `examples/ledger/importers.toml` ou le plan de comptes.
- La dépendance `debloquer-import-livre` est **levée** ; le change peut être
  implémenté.
