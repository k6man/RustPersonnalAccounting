# Proposition — guillemets du libellé à l'import

## Why

Le parseur de la preview retire les guillemets qui délimitent les chaînes d'une en-tête. Un nom de
marchand qui contient lui-même un guillemet arrive échappé dans la sortie de `rledger`, et le
comportement attendu n'est écrit nulle part : la spec dit seulement « sans guillemets parasites »
(`Import de relevé`) et « sans guillemets résiduels » (scénario `Tiers et libellé séparés`), ce qui se
lit aussi bien comme « retirer les délimiteurs » que comme « retirer tout guillemet ».

Le cas n'est pas théorique : avec un `<NAME>BOUTIQUE "DU COIN"</NAME>` dans un relevé OFX,
`rledger extract` (0.25.0) produit

```beancount
2026-04-19 * "BOUTIQUE \"DU COIN\"" "BOUTIQUE \"DU COIN\" - PRLV NETFLIX" ^ofx-BNP-20260419-1
```

et le brouillon doit porter `BOUTIQUE "DU COIN"` — sans barre oblique, sans perdre la fin du nom, et
sans prendre le `^` du libellé pour un lien. Le retour d'écriture est couvert par l'amont : le
formateur de rustledger ré-échappe payee et narration (`escape_string`), donc le ledger écrit reste
valide.

Le comportement est déjà correct (testé depuis `c6c5931`) ; ce change ne corrige rien, il **écrit la
règle** pour que « sans guillemets parasites » ne puisse plus être lu comme « supprimer les
guillemets du texte ».

## What Changes

- Delta `importer-releve` : `MODIFIED` du requirement `Import de relevé` — la phrase finale distingue
  les guillemets **délimitants** (retirés) d'un guillemet **présent dans le relevé** (conservé) ; ses
  quatre scénarios sont recopiés, et le scénario `Guillemet dans le nom du marchand` s'y ajoute.
- Le texte du requirement est resserré à 470 caractères pour rester sous la limite de 500 de
  `openspec validate --strict` : « corrigé (libellé et contrepartie) » au lieu de « (libellé et compte
  de contrepartie) », et la provenance « produit par l'extraction » tombe (le requirement porte déjà
  sur l'extraction, et les scénarios la nomment). Aucun comportement décrit n'est perdu.
- `crates/rpa-gui/tests/import_gui.rs` : le test `entete_guillemets_echappes_et_chaine_non_refermee`
  est scindé. Les guillemets échappés deviennent
  `guillemet_du_marchand_conserve_dans_tiers_et_libelle`, marqué
  `// spec: importer-releve/Import de relevé/Guillemet dans le nom du marchand` ; la chaîne non
  refermée reste un test séparé, **hors spec**, commenté comme garde-fou.
- Aucun changement de comportement, de format de ledger, de writer ni de profil.

Un scénario ajouté ne peut pas voyager seul dans un delta OpenSpec : `## ADDED Requirements` porte des
requirements entiers, et redéclarer `Import de relevé` là créerait un doublon à l'archive. Le
scénario est donc le cinquième de `Import de relevé`, dans le bloc `MODIFIED`.

La chaîne non refermée reste hors spec : `rledger` sérialise un AST et referme toujours ses chaînes,
l'entrée n'est atteignable que par une sortie corrompue. Le test garde le parseur honnête, la spec n'a
rien à en promettre.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `importer-releve` : `Import de relevé` — phrase finale précisée, cinquième scénario
  `Guillemet dans le nom du marchand`.

## Impact

- `openspec/changes/guillemets-libelle-import/specs/importer-releve/spec.md` : delta.
- `crates/rpa-gui/tests/import_gui.rs` : un test scindé en deux, un marqueur `// spec:` ajouté.
- Aucun fichier de `crates/` hors test, aucun ledger, aucune dépendance.
