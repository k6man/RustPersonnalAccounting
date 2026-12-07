# Proposition — couvrir le parcours Journal

## Why

`parcourir-journal` concentre 7 des 37 scénarios encore sans marqueur, et c'est le parcours où une
régression ne se voit pas : la relocalisation par empreinte, la confirmation de suppression et le
recalage de page protègent l'écriture et la sélection contre le mauvais ligne. Trois scénarios sont
déjà tenus par des tests qui n'ont simplement pas de marqueur (molette, Page↑↓, empreinte
introuvable) ; quatre n'ont pas de test dédié.

L'audit du code a par ailleurs révélé un écart réel sur `Molette` : la spec exige une sélection
« bornée à la dernière ligne affichée », mais `App::on_mouse` (branche Journal de `app.rs`) passe le
nombre de lignes **filtrées** à `descendre`/`monter`, alors que les flèches passent la taille de la
page (`views/journal.rs`). Sur 250 transactions, la molette depuis la dernière ligne de la page 0 met
la sélection à 100 dans un tableau de 100 lignes : le surlignage disparaît, puis la sélection continue
d'augmenter jusqu'à 249 sans rien afficher. Le comportement spécifié n'existe donc pas au-delà d'une
page ; le test ne peut pas être honnête sans corriger ce passage à la taille de page.

## What Changes

- Poser les marqueurs sur les tests existants qui couvrent le scénario :
  - `Navigation clavier et molette/Molette` — `journal_molette_deplace_la_selection` (bornes haut/bas)
    complété par un test applicatif de la borne « dernière ligne affichée » sur 250 lignes.
  - `Pagination du journal/Page suivante` et `Page précédente` —
    `journal_page_down_et_up_selectionnent_la_tete`.
  - `Modification par empreinte/Empreinte introuvable` —
    `relocalisation_par_empreinte_et_refus_si_absente`.
- Écrire les tests manquants :
  - `Liste des transactions/Plus de 50 transactions` : la page 0 d'un journal de 60 lignes porte les
    60 (aucune limite à 50), `par_page` reste 100.
  - `Liste des transactions/Plus de 100 transactions` : sur 250 transactions, les pages successives
    couvrent 0..250 sans trou ni recouvrement (Page↓ jusqu'à la dernière page, puis Page↑).
  - `Suppression avec confirmation/Annulation` : dans la modale ouverte, une autre touche qu'Entrée
    (et un clic gauche) l'annule, sans aucune demande d'écriture.
  - `Pagination du journal/Filtre réduisant le total` : page 2 sur 250 lignes, filtre qui ne laisse
    que quelques lignes → le rendu ramène la page à 0 et borne la sélection.
  - `Modification par empreinte/Directives avant les transactions` : avec des directives non-transactions
    avant les transactions, l'index rendu par `localiser` n'est pas la position d'affichage et pointe la
    bonne transaction (assertions sur `snapshot.transaction(index)`).
- Corriger la borne de la molette : `App::on_mouse` passe la taille de la page affichée, comme les
  flèches, au lieu du total filtré. Rétablit un comportement **déjà spécifié**, donc sans delta de
  spec (`skip_specs: true`), avec le test de non-régression ci-dessus.
- Régénérer `openspec/specs-tests-non-couverts.txt` : dette 37 → 30, et mettre les compteurs de
  `GAPS.md` à jour.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : les six scénarios autres que `Molette` décrivent un comportement que le code tient déjà, et
`Molette` est un bug qui contredit sa spec (correctif + test de non-régression, pas de changement de
comportement attendu). D'où `skip_specs: true`.

## Impact

- `crates/rpa-gui/src/app.rs` : branche Journal de `on_mouse` (taille de page) et tests applicatifs
  (annulation de la modale, molette bornée).
- `crates/rpa-gui/src/views/journal.rs` / `crates/rpa-gui/tests/gui_tui.rs` :
  `journal_page_down_et_up_selectionnent_la_tete` renforcé, tests 50/100 transactions et recalage de
  page après filtre.
- `crates/rpa-gui/tests/e2e_saisie.rs` : `relocalisation_par_empreinte_et_refus_si_absente` renforcé
  (directives avant les transactions, absence d'écriture sur empreinte introuvable).
- `openspec/specs-tests-non-couverts.txt`, `openspec/GAPS.md` (compteurs 250 · 213 · 37 → 250 · 220 ·
  30).
- Aucune spec modifiée, aucun format de fichier touché.
