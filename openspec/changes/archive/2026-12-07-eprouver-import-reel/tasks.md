# Tasks — éprouver l'import réel

## 0. Dépendance bloquante

- [x] 0.1 Attendre la relecture, l'implémentation et l'archivage de `debloquer-import-livre`.
- [x] 0.2 Vérifier après archivage que les neuf profils ont des replis ouverts et que les 27 comptes du dictionnaire marchand sont ouverts.
- [x] 0.3 Dépendance levée ; les sections 2 et 3 peuvent commencer.

## 1. Fixtures anonymisées pour les neuf profils

- [x] 1.1 Créer `crates/rpa-gui/tests/fixtures/import/README.md` : données fictives, aucun IBAN ni identifiant réel, dates et FITID fixes.
- [x] 1.2 Ajouter les CSV `credit-mutuel-2026-04.csv`, `boursorama-2026-04.csv`, `lcl-2026-04.csv`, `bnp-2026-04.csv`, `generic-eur-2026-04.csv`, `generic-usd-2026-04.csv`.
- [x] 1.3 Ajouter les OFX `credit-mutuel-2026-04.ofx`, `boursorama-2026-04.ofx`, `bnp-2026-04.ofx`.
- [x] 1.4 Vérifier que chaque fixture correspond aux options exactes de son profil livré (date, locale, délimiteur, colonnes, devise).

## 2. Porte bloquante : comptes de contrepartie

- [x] 2.1 Inventorier les 9 profils livrés et leurs `default_expense` / `default_income`, explicites ou par défaut moteur.
- [x] 2.2 Vérifier dans `examples/ledger/accounts.beancount` que ces comptes de repli sont ouverts : CSV oui, OFX via `ouvrir-replis-ofx`.
- [x] 2.3 Pour chaque profil, lancer une extraction **sans écriture** sur sa fixture et parser la preview avec `parser_sortie_beancount`.
- [x] 2.4 Comparer chaque compte de posting produit aux comptes ouverts du snapshot ; les previews ne contiennent que des comptes ouverts.
- [x] 2.5 Si un compte manque : arrêter l'implémentation, consigner le constat (profil, compte, fixture) et ouvrir `ouvrir-replis-ofx`. Ne pas ajouter de configuration de test, ne pas ouvrir de compte et ne pas modifier les profils ici.
- [x] 2.6 Ne passer aux tests E2E qu'après archivage de `ouvrir-replis-ofx` et vérification que toutes les previews ne contiennent que des comptes ouverts.

## 3. Tests de bout en bout

- [x] 3.1 Ajouter `crates/rpa-gui/tests/import_reel.rs` : copie scratch de `examples/ledger/`, `importers.toml` livré inchangé, worker public, timeouts bornés et nettoyage.
- [x] 3.2 Tester les 6 profils CSV : preview, dates, tiers, libellés, montants, devises et signes.
- [x] 3.3 Tester les 3 profils OFX : nombre de transactions, FITID/libellés, montants et devises.
- [x] 3.4 Pour chaque profil, écrire via `Command::ImporterEcrire` puis vérifier le snapshot rechargé, le fichier mensuel et la variation du solde du compte cible.
- [x] 3.5 Vérifier qu'aucun profil de test ni compte de repli substitut n'a été injecté dans le scratch.
- [x] 3.6 Réimporter un relevé après écriture et vérifier que toutes ses lignes sont marquées doublons, sans nouvelle écriture.
- [x] 3.7 Si `rledger` est absent, afficher un message explicite et arrêter le test ; en CI, exiger le chemin complet.
- [x] 3.8 Si un test révèle un autre écart de comportement : s'arrêter, documenter le cas et ouvrir un change de correctif ; ne pas modifier le comportement ici. Le bug de lancement Tokio du worker, qui rétablit le comportement déjà spécifié, est corrigé avec ce test de non-régression (AGENTS.md).

## 4. Vérification

- [x] 4.1 Lancer `cargo test -p rpa-gui --test import_reel` avec `rledger` 0.25.0 et vérifier qu'il passe.
- [x] 4.2 Lancer `just check` et vérifier qu'il est vert.
- [x] 4.3 Lancer `openspec validate --all --strict` et vérifier zéro erreur.
- [x] 4.4 Vérifier que la dette reste à 68 scénarios et qu'aucune spec n'a été modifiée.

## Workflow follow-up

- Faire relire ce change avant toute implémentation.
- `debloquer-import-livre` et `ouvrir-replis-ofx` sont archivés ; les neuf profils sont prêts.
- Archiver avec `openspec archive eprouver-import-reel` dans le dernier commit, puis `openspec validate --all --strict`.
