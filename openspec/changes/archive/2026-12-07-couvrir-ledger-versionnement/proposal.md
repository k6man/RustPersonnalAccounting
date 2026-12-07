# Proposition — couvrir la résolution du ledger et le versionnement

## Why

La dette de traçabilité est à 68 scénarios, dont 31 sur les deux parcours du ledger lui-même :
`ouvrir-ledger` (20) et `valider-et-versionner` (11). Ce sont les chemins où une régression ne se voit
pas à l'écran mais se paie : une résolution fausse écrit dans le mauvais dépôt ou retombe
silencieusement sur le ledger d'exemple, et un commit non validé inscrit un ledger invalide dans
l'historique. Beaucoup de comportements sont déjà exercés par des tests qui ne portent pas le
marqueur `// spec:` ; les autres — priorité de résolution, badge d'exemple, include d'allocations,
soldes datés, bannière d'échec, watcher, hook pre-commit, message suggéré, statut par fichier,
séparation des dépôts — n'ont pas de test dédié.

## What Changes

- Auditer les tests existants des deux capabilities et poser d'abord les marqueurs `// spec:` sur
  ceux qui couvrent réellement un scénario (résolution, chargement, CLI `check`/`balances`, git).
- Ajouter les tests manquants pour les 31 scénarios :
  - `ouvrir-ledger` : 4 (chaîne de résolution par priorité), 1 (pas de repli silencieux),
    1 (badge d'exemple par argument), 1 (réglages désactivés), 2 (chargement et include manquant),
    1 (directive synthétisée), 2 (soldes début de journée / fin de ledger), 1 (plafond déclaré),
    2 (include allocations présent / absent), 2 (watcher et répertoire absent),
    2 (échec au démarrage / au rechargement).
  - `valider-et-versionner` : 4 (commit refusé ou accepté), 3 (hook pre-commit et son installation),
    1 (message suggéré sur plusieurs mois), 1 (statut cumulé d'un fichier modifié puis indexé),
    1 (dépôt introuvable), 1 (écran Git séparé du dépôt logiciel).
- Retirer les 31 entrées de `openspec/specs-tests-non-couverts.txt` : la dette passe de 68 à 37.
- Aucun changement de comportement prévu. Si un test révèle un écart spec ↔ code, s'arrêter, le
  documenter dans `openspec/GAPS.md` et ouvrir un change de correctif : ce change ne modifie ni le
  code ni les specs.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : ce change ne modifie que des tests et des marqueurs de traçabilité
(`skip_specs: true`).

## Impact

- Tests de `crates/rpa-core` (résolution, snapshot, CLI), `crates/rpa-git` (commit, hook, message,
  statut) et `crates/rpa-gui` (watcher, écran Git, bannière).
- `openspec/specs-tests-non-couverts.txt` et les compteurs de `openspec/GAPS.md`.
- Aucun fichier de production.
