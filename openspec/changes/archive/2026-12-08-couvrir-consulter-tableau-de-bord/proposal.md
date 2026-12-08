# Proposition — couvrir le parcours Tableau de bord

## Why

`consulter-tableau-de-bord` garde 5 des 7 scénarios sans marqueur, et ce sont ceux que l'utilisateur
regarde en premier : soldes clés, jauges de plafond, patrimoine net, poste en dépassement. Trois
comportements sont déjà tenus par des tests sans marqueur (soldes de fin de ledger, tri des
dépassements, états de jauge), mais deux trous sont réels : `EtatJauge::fraction` — le plafonnement
à 1 qu'exige « Remplissage borné » — n'est appelé par aucun test, et l'exclusion d'Equity n'est
vérifiée qu'indirectement par un total figé, sans rien qui isole un compte d'ouverture. Le seuil
d'alerte n'est testé qu'à 95 % et 4,5 %, jamais à 90 % pile, la borne que la spec nomme.

## What Changes

- Poser les marqueurs sur les tests existants qui couvrent déjà le scénario :
  - `Soldes des comptes clés/Ledger d'exemple` — `soldes_et_patrimoine_du_tableau_de_bord`
    (`tests/viewmodel.rs`) épingle les trois soldes de fin de ledger (6 877,39 / 19 602,49 /
    10 466,99).
  - `Jauges de plafond à trois états/Seuil d'alerte` — `jauges_de_plafond_dans_le_vert`, complété
    par la borne exacte : 90,0 % → alerte, juste en dessous → normal, 100 % pile → alerte (le
    dépassement commence au-delà de 100 %).
  - `Budget vs réel du mois courant/Poste en dépassement` — `budget_du_mois_courant_present_et_trie`,
    qui vérifie qu'après la première ligne non dépassée il n'y a plus aucun dépassement.
- Écrire les tests manquants :
  - `Jauges de plafond à trois états/Remplissage borné` : test unitaire de `EtatJauge::fraction` —
    solde au-delà du plafond → 1,0 (jamais > 1), solde nul → 0,0, plafond nul avec solde → 1,0 ;
    l'état reste `Depassement` et le rendu affiche 100 %.
  - `Patrimoine net/Equity d'ouverture` : ledger synthétique portant 1 000 € d'actifs contre
    −1 000 € en `Equity:Soldes-Ouverture` — le patrimoine net vaut 1 000, pas 0 : l'ouverture
    n'entre pas dans le calcul.
- Vérifier par mutation que chaque test mord (plafond de `fraction`, filtre `est_actif_ou_passif`,
  borne des 90 %).
- Régénérer `openspec/specs-tests-non-couverts.txt` : dette 7 → 2, et mettre les compteurs de
  `GAPS.md` à jour (250 · 248 · 2).
- Si un test nouveau échoue, le comportement spécifié est absent : corriger le code dans ce même
  change et le consigner dans `GAPS.md`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : les cinq scénarios décrivent du comportement déjà implémenté (specs issues du backfill).
D'où `skip_specs: true`.

## Impact

- `crates/rpa-gui/tests/viewmodel.rs` : marqueurs soldes et seuil d'alerte (avec la borne exacte),
  tests `fraction` et Equity d'ouverture sur ledger synthétique.
- `crates/rpa-gui/tests/gui_tui.rs` : marqueur sur le tri des dépassements, assertion que la jauge
  en dépassement rend 100 %.
- `openspec/specs-tests-non-couverts.txt`, `openspec/GAPS.md` (compteurs 243 · 7 → 248 · 2).
- Aucune spec modifiée, aucun format de fichier touché, aucune I/O nouvelle en production.
