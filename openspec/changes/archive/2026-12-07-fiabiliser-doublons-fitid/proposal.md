# Proposition — reconnaître un doublon d'import par son FITID

## Why

La détection de doublons compare date, compte, montant, devise et libellé. Or le libellé est la
partie la plus fragile d'un relevé : la banque le réécrit (« CARTE 12/04 CARREFOUR » puis
« CARREFOUR MARKET »), et une réimportation réinsère alors des écritures déjà présentes. Le FITID
(identifiant OFX stable) est déjà transporté de bout en bout depuis `conserver-fitid-ofx` et écrit
comme lien `^ofx-…` dans le ledger : c'est le seul identifiant qui survit à une reformulation.

Symétriquement, deux achats réellement distincts le même jour, du même montant et au même libellé
sont aujourd'hui signalés doublons l'un de l'autre, alors que leurs FITID diffèrent.

## What Changes

- `marquer_doublons` : pour un brouillon qui porte un FITID, la décision se prend **uniquement** sur
  la présence de ce lien dans le ledger ; le repli date + compte + montant + devise + libellé ne sert
  qu'aux relevés sans FITID (CSV).
- Deux scénarios ajoutés à `importer-releve/Détection des doublons` : libellé réécrit par la banque
  (même FITID → doublon), et deux achats jumeaux à FITID distincts (aucun doublon).
- Tests : réimport OFX avec libellé changé, et deux lignes jumelles à FITID différents.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `importer-releve` : `Détection des doublons` précise la règle FITID et gagne deux scénarios.

## Impact

- `crates/rpa-gui/src/worker.rs` (`marquer_doublons`, `est_doublon`) et ses tests.
- `openspec/specs/importer-releve/spec.md` (fusion à l'archive).
- Aucune écriture de ledger, aucun format de fichier modifié.
