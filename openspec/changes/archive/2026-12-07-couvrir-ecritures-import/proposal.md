# Proposition — couvrir les scénarios critiques d'écriture et d'import

## Why

La dette de traçabilité est à 81 scénarios, dont 13 sur le chemin d'écriture et
l'import : pré-vérification, verrou, validation du brouillon, équilibrage,
devise, tags, refus conservant le brouillon, doublons et profil d'import par
défaut. Ce sont les comportements dont une régression peut corrompre ou
invalider le ledger, ou faire perdre une saisie. Plusieurs tests existent déjà
mais ne portent pas le marqueur `// spec:`.

## What Changes

- Auditer les tests existants des trois capabilities et **poser d'abord les
  marqueurs `// spec:`** sur ceux qui couvrent réellement un scénario.
- Ajouter les tests manquants pour couvrir exactement les 13 scénarios :
  - `garantir-integrite-ecritures` : 2 (pré-vérification d'un compte fermé,
    écritures concurrentes).
  - `saisir-transaction` : 7 (ligne d'équilibrage, mode édition, devise par
    défaut, refus conservant le brouillon, tags, déséquilibre, ligne vide).
  - `importer-releve` : 4 (réimport/doublons, profil par défaut présent,
    absent, non configuré).
- Retirer les 13 entrées correspondantes de
  `openspec/specs-tests-non-couverts.txt` : la dette passe de 81 à 68.
- Aucun changement de comportement prévu. Si un test révèle un bug, s'arrêter
  et ouvrir un change de correctif plutôt que modifier le comportement ici.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : ce change ne modifie que des tests et des marqueurs de traçabilité.
`.openspec.yaml` porte `skip_specs: true`.

## Impact

- `crates/rpa-core/tests/writer.rs` (pré-vérification, verrou).
- `crates/rpa-gui/tests/saisie.rs`, `crates/rpa-gui/tests/e2e_saisie.rs`,
  éventuellement `crates/rpa-gui/src/app.rs` (mode édition, refus conservant le
  brouillon).
- `crates/rpa-gui/tests/import_gui.rs` et/ou `crates/rpa-gui/tests/gui_tui.rs`
  (doublons, profil par défaut).
- `openspec/specs-tests-non-couverts.txt` et `openspec/GAPS.md` (compteurs).
- Aucun changement de ledger, de format ou de dépendance.
