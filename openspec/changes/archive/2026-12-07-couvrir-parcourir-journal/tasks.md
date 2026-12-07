# Tasks — couvrir le parcours Journal

## 1. Marqueurs sur l'existant

- [x] 1.1 `Navigation clavier et molette/Molette` : marqueur sur `journal_molette_deplace_la_selection` (bornes haut/bas via `descendre`/`monter`).
- [x] 1.2 `Pagination du journal/Page suivante` et `Page précédente` : marqueurs sur `journal_page_down_et_up_selectionnent_la_tete`, en y ajoutant l'assertion de tranche (page 1 = lignes 100..200 d'un journal de 250).
- [x] 1.3 `Modification par empreinte/Empreinte introuvable` : marqueur sur `relocalisation_par_empreinte_et_refus_si_absente`, en y ajoutant l'assertion d'absence d'écriture (octets du ledger identiques après le refus).

## 2. Correctif de la molette

- [x] 2.1 Dans `App::on_mouse` (branche Journal), passer à `monter`/`descendre` le nombre de lignes de la page affichée (`pagination.tranche(total)`), comme `on_key`, au lieu du total filtré.
- [x] 2.2 Test de non-régression applicatif : journal de 250 lignes, sélection sur la dernière ligne de la page 0, plusieurs crans de molette vers le bas → la sélection reste sur cette dernière ligne (pas d'index au-delà de la page, surlignage conservé) ; un cran vers le haut revient à la ligne précédente.
- [x] 2.3 Vérifier que la molette hors Journal (Tableau de bord, Budget) n'est pas affectée.

## 3. Tests manquants

- [x] 3.1 `Liste des transactions/Plus de 50 transactions` : journal de 60 lignes, page 0 = lignes 0..60, `pages` = 1 (aucune limite à 50).
- [x] 3.2 `Liste des transactions/Plus de 100 transactions` : journal de 250 lignes, Page↓ jusqu'à la dernière page puis Page↑ ; les tranches successives couvrent 0..250 sans trou.
- [x] 3.3 `Suppression avec confirmation/Annulation` : confirmation ouverte, une touche autre qu'Entrée l'annule (et un clic gauche aussi) ; aucune demande d'écriture (`en_chargement` inchangé, confirmation vidée).
- [x] 3.4 `Pagination du journal/Filtre réduisant le total` : page 2 sur 250 lignes, filtre ne laissant que quelques lignes, rendu → page ramenée à 0 et sélection bornée à la dernière ligne filtrée.
- [x] 3.5 `Modification par empreinte/Directives avant les transactions` : ledger où des `open` précèdent les transactions ; `localiser` avec un index erroné rend l'index du ledger de la bonne transaction (`snapshot.transaction(index)` vérifié), pas la position d'affichage.

## 4. Traçabilité et compteurs

- [x] 4.1 Poser les 7 marqueurs `// spec: parcourir-journal/…` sur les tests ci-dessus.
- [x] 4.2 Régénérer `openspec/specs-tests-non-couverts.txt` (dette 37 → 30) et mettre les compteurs de `openspec/GAPS.md` à jour (250 · 220 · 30).
- [x] 4.3 Vérifier qu'aucun marqueur ne pointe un scénario renommé.

## 5. Vérification finale

- [x] 5.1 Lancer `just check` et vérifier qu'il est vert.
- [x] 5.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive couvrir-parcourir-journal` dans le dernier commit (tests, correctif,
  dette et GAPS ensemble), puis `openspec validate --all --strict`.
