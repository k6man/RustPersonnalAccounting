# Proposition — couvrir le parcours Budget

## Why

`piloter-budget` concentre 10 des 30 scénarios encore sans marqueur, et c'est le parcours où une
régression est silencieuse : le budget est la référence à laquelle le réel est comparé. Un prorata
de mois, un rattachement de commentaire ou un report cumulé qui dérive ne casse rien, il fausse des
chiffres. Quatre scénarios sont déjà tenus par des tests qui n'ont simplement pas de marqueur
(prorata mi-mois, round-trip à valeur égale, commentaire non adjacent, rollover en dépassement) ;
six n'ont pas de test dédié.

L'audit du code confirme que les dix comportements sont déjà implémentés : `BudgetGrid` construit
la grille via `Budgets::compare` (fenêtre mensuelle, `children = true`, réel compté à partir du
début d'effet), `RolloverSeries` calcule le cumul annuel avec report négatif, `commentaires` joint
les lignes `;` contiguës et `set_comment` n'en réécrit qu'une, `month_start`/`month_start_exclusive`
retournent `Option`. Aucun delta de spec n'est donc nécessaire : ce lot ne fait que rendre la
traçabilité vérifiable, et corrigera le code si un test nouveau contredit sa spec.

## What Changes

- Poser les marqueurs sur les tests existants qui couvrent le scénario :
  - `Grille postes × 12 mois/Directive datée en milieu de mois` —
    `directive_datee_en_milieu_de_mois_pro_rata` (300 daté du 11 avril → 200 en avril, 300 en mai).
  - `Compatibilité Fava/Round-trip` — `set_cell_meme_valeur_fichier_octet_par_octet_identique`
    (édition à valeur égale → fichier identique octet pour octet).
  - `Commentaires de lignes budgétaires/Commentaire non adjacent` —
    `separateur_vide_casse_le_rattachement`, étendu au séparateur `#` (la spec nomme les deux).
  - `Rollover « cumul annuel »/Dépassement` — `rollover_cumule_avec_report_negatif`, recentré sur
    le dépassement (disponible négatif puis report sortant).
- Écrire les tests manquants :
  - `Calendrier sûr/Mois invalide` : `month_start(2026, 0)` et `month_start(2026, 13)` rendent
    `None` (et un mois valide rend une date), sans panic.
  - `Grille postes × 12 mois/Poste sans directive en vigueur` : budget en vigueur à partir de mars ;
    janvier et février valent zéro, mars porte le montant.
  - `Grille postes × 12 mois/Réel avant le début d'effet` : budget prenant effet le 15 mars, dépense
    le 5 mars et dépense le 20 mars ; le réel de mars ne compte que la seconde (le filtre de début
    d'effet mord, sans lui le réel vaudrait la somme des deux).
  - `Rollover « cumul annuel »/Mois sous le budget` : un mois sous son budget augmente le
    disponible du mois suivant du montant de l'écart.
  - `Commentaires de lignes budgétaires/Commentaire multi-lignes édité à la main` : deux lignes `;`
    contiguës au-dessus d'une directive lues comme un seul texte, puis réécriture par `set_comment`
    qui n'en laisse qu'une.
  - `Budget d'épargne/Compte d'épargne budgété` : ligne `Assets:Epargne:LivretA` budgétée 200, intérêts
    de 5 crédités sur ce compte ; la ligne est budgétée et son réel vaut 5.
- Régénérer `openspec/specs-tests-non-couverts.txt` : dette 30 → 20, et mettre les compteurs de
  `GAPS.md` à jour (250 · 230 · 20).
- Si l'un des six tests nouveaux échoue, le comportement spécifié est absent : corriger le code dans
  ce même change et le consigner dans `GAPS.md` (comme la molette du lot Journal).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : les dix scénarios décrivent un comportement que le code tient déjà (specs issues du
backfill). D'où `skip_specs: true` ; un écart découvert par un test sera traité comme un bug, pas
comme un changement de spec.

## Impact

- `crates/rpa-budget/src/grid.rs` : test unitaire `Mois invalide` (`month_start`).
- `crates/rpa-budget/tests/pure_budget.rs` : marqueur prorata, tests poste sans directive, réel avant
  début d'effet, épargne, rollover « mois sous le budget » ; scission du test rollover existant en
  deux scénarios.
- `crates/rpa-budget/src/commentaires.rs` : séparateur `#` ajouté au test de non-rattachement.
- `crates/rpa-budget/tests/commentaires_budget.rs` : test de commentaire multi-lignes édité à la main.
- `crates/rpa-budget/tests/writer_budget.rs` : marqueur round-trip.
- `openspec/specs-tests-non-couverts.txt`, `openspec/GAPS.md` (compteurs 220 · 30 → 230 · 20).
- Aucune spec modifiée, aucun format de fichier touché, aucune I/O nouvelle hors copie scratch.
