# Tasks — conserver les FITID OFX

## 1. Extraction

- [x] 1.1 Remplacer le tuple de `parser_ligne_entete` par une en-tête typée `Entete` (date, flag, tiers, libellé, liens).
- [x] 1.2 Ajouter `liens_entete` : jetons `^…` de l'en-tête, hors chaînes entre guillemets, préfixe retiré.
- [x] 1.3 Porter les liens dans `TransactionImportee.liens` depuis `parser_sortie_beancount`.
- [x] 1.4 Vérifier que le lien ne fuit ni dans le tiers ni dans le libellé.

## 2. Tests

- [x] 2.1 Test unitaire `lien_ofx_conserve_jusqu_au_brouillon` dans `crates/rpa-gui/tests/import_gui.rs`, marqueur `// spec: importer-releve/Liens du relevé conservés/Lien OFX conservé à l'écriture`.
- [x] 2.2 Assertion dans `crates/rpa-gui/tests/import_reel.rs` : liens attendus par opération des trois profils OFX, aucun lien pour les six CSV.
- [x] 2.3 Assertion sur le fichier mensuel écrit : chaque FITID `^ofx-…` y figure après `ImporterEcrire`.
- [x] 2.4 Vérifier que le réimport marque toujours les doublons (aucune nouvelle écriture).

## 3. Documentation

- [x] 3.1 Delta `importer-releve` : nouvelle exigence « Liens du relevé conservés » (pas de modification de « Import de relevé », dont le texte dépasserait la limite de longueur).
- [x] 3.2 `openspec/GAPS.md` : déplacer l'écart FITID en historique avec sa résolution.

## 4. Vérification

- [x] 4.1 `cargo test -p rpa-gui --test import_gui lien_ofx_conserve_jusqu_au_brouillon` vert.
- [x] 4.2 `CI=1 cargo test -p rpa-gui --test import_reel` vert.
- [x] 4.3 `just check` vert.
- [x] 4.4 `openspec validate --all --strict` sans erreur.

## Workflow follow-up

- Archiver ce change dans son dernier commit (`openspec archive conserver-fitid-ofx`), puis revalider.
- Conserver `openspec/changes/archive/2026-12-07-eprouver-import-reel/tasks.md` 3.3 sans amendement : elle devient vraie par ce change.
