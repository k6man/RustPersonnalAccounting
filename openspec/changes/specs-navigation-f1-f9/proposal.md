# Proposal

## Why

Le routage `Ctrl+1..9` a été retiré du code au profit de `F1..F9` (commits `112478f`,
`4249ffc`, `c7e79e0`), mais les specs `naviguer-application` et
`afficher-aide-raccourcis` décrivent encore `Ctrl+1..9` comme un raccourci supporté.
Ces specs, reconstruites par backfill, sont donc **fausses par rapport au comportement
réel du logiciel** : AGENTS.md impose de passer par un change pour corriger une spec
fausse, jamais par édition manuelle de `openspec/specs/`.

## What Changes

- `naviguer-application` : les requirements « Écran unique à onglets »,
  « Routage clavier par priorité » et « Barre d'aide permanente » ne mentionnent plus
  `Ctrl+1..9`. Le scénario « Dernier écran » ne conserve que `F9` ; le scénario
  « Aide affichée » n'exige plus que la barre mentionne `F1..F9`.
- `afficher-aide-raccourcis` : le scénario « Contenu contextuel » cite les raccourcis
  globaux (`Esc`, `q`, `?`, `F1..F9`) au lieu de `Ctrl+1..9`.
- **Aucun changement de code** : le comportement applicatif (`F1..F9` seuls) est déjà
  en place et commité. Ce change corrige la spec pour la rendre fidèle au logiciel.
- Les noms des scenarios sont inchangés : la traçabilité spec → test
  (`// spec:` / `verifier-specs`) reste valide après archive.

## Capabilities

### New Capabilities

Aucun.

### Modified Capabilities

- `naviguer-application` : requirements « Écran unique à onglets »,
  « Routage clavier par priorité » et « Barre d'aide permanente » — retrait des
  mentions `Ctrl+1..9` (comportement `F1..F9` seul).
- `afficher-aide-raccourcis` : requirement « Overlay d'aide contextuelle »,
  scénario « Contenu contextuel » — raccourcis globaux `F1..F9`.

## Impact

- **Specs uniquement** : à l'archive (`just archiver specs-navigation-f1-f9`), les deltas
  fusionneront dans `openspec/specs/naviguer-application/spec.md` et
  `openspec/specs/afficher-aide-raccourcis/spec.md`.
- **Code** : aucun. **Tests** : aucun ajout nécessaire — les marqueurs existants
  (`touches_fonction_changent_d_ecran`, `barre_d_aide_cite_les_neuf_ecrans`, etc.)
  couvrent déjà les scenarios modifiés.
- **Hors périmètre** : le défilement de la heatmap des Rapports (point I10 de la revue
  TUI) serait un nouveau comportement à spécifier dans un change distinct ; il n'est
  pas traité ici.
