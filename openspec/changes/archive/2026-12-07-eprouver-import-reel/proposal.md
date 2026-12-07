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
`debloquer-import-livre` est archivé pour les CSV : les replis pointent vers
`Expenses:Divers` / `Income:Autres` et les comptes du dictionnaire sont ouverts.

La sonde OFX révèle un second blocage : les profils `type = "ofx"` ignorent
`default_expense`/`default_income` et produisent `Expenses:Unknown`, absent du
plan. Le correctif `ouvrir-replis-ofx` est archivé : les deux comptes techniques
sont ouverts et les E2E OFX peuvent être joués.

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
  profil, le compte et le fichier concerné. Les correctifs correspondants sont
  `debloquer-import-livre` (replis CSV) et `ouvrir-replis-ofx` (replis OFX). Ne
  pas contourner le blocage avec une configuration de test.
- Une fois `debloquer-import-livre` et `ouvrir-replis-ofx` implémentés et archivés, ajouter
  `crates/rpa-gui/tests/import_reel.rs` : `Command::Importer` →
  `LoadOutcome::Importe` → `Command::ImporterEcrire` → rechargement du ledger
  scratch, pour les neuf profils, avec vérification des dates, libellés,
  montants, devises, contreparties et fichiers mensuels.
- Réimporter un relevé après écriture pour vérifier le marquage local des
  doublons.
- Ne modifier aucun comportement attendu, aucune spec, aucun profil livré et
  aucun writer dans ce change. Le bug de lancement Tokio du worker, qui empêchait
  `Command::Importer` de fonctionner, est corrigé comme bug rétablissant le
  comportement déjà spécifié, avec ce test de non-régression.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : ce change n'ajoute que des fixtures, une sonde et, après levée du
blocage, des tests. `.openspec.yaml` porte `skip_specs: true`.

## Impact

- `crates/rpa-gui/tests/fixtures/import/` (9 relevés, README).
- `crates/rpa-gui/tests/import_reel.rs` (nouveau).
- `crates/rpa-gui/src/worker.rs` : lancement de `rledger` dans le runtime Tokio.
- `examples/ledger/accounts.beancount` et son README : comptes OFX ouverts par
  `ouvrir-replis-ofx`, pas par ce change.
- Aucun changement de code dans `rpa-core` ; son test d'extraction est étendu
  pour couvrir le repli OFX. Aucun changement dans les writers, les specs ou
  `examples/ledger/importers.toml`.
- Les dépendances `debloquer-import-livre` et `ouvrir-replis-ofx` sont **levées**.
