# Tasks — couvrir le parcours Analyse de l'année

## 1. Marqueurs sur l'existant

- [ ] 1.1 `Agrégats du rapport annuel/Aucune transaction l'an dernier` : marqueur sur `rapports_comparaison_n_vs_n1_absente_ou_presente_selon_les_donnees` (`tests/rapports_git.rs`).

## 2. Tests manquants

- [ ] 2.1 `Agrégats du rapport annuel/Catégorie à un seul segment` : test unitaire de `categorie_de` — `Expenses:Divers` reste entier, `Expenses:Alimentation:Courses` se réduit à `Expenses:Alimentation`.
- [ ] 2.2 `Répartition des dépenses/Plus de huit catégories` : test unitaire de `repartition` avec 10 catégories — 9 lignes, top 8 décroissant, `Autres (2 postes)`, somme préservée.
- [ ] 2.3 `Cascade annuelle/Pas de double compte` : ledger synthétique (salaire, intérêts sur `Assets:Epargne:*`, dépense) — intérêts comptés une seule fois dans les revenus, `epargne` en barre d'information, identité `revenus − dépenses = Δ patrimoine` (l'ajout d'`epargne` la casserait).
- [ ] 2.4 `Budget vs réel groupé/Cohérence des écrans` : test de rendu comparant l'ordre des postes affichés par le tableau de bord et par le mini-onglet « Budget vs réel » des graphiques.

## 3. Renforcement

- [ ] 3.1 `Mini-onglets des graphiques/Onglet suivant` : `graphiques_bascule_onglets` passe par `graphiques::on_key` (←/→), vérifie que le bloc affiché change de titre à chaque onglet et s'arrête à la borne haute.

## 4. Traçabilité et compteurs

- [ ] 4.1 Poser les 6 marqueurs `// spec: analyser-annee/…` sur les tests ci-dessus.
- [ ] 4.2 Régénérer `openspec/specs-tests-non-couverts.txt` (dette 13 → 7) et mettre les compteurs de `openspec/GAPS.md` à jour (250 · 243 · 7).
- [ ] 4.3 Vérifier qu'aucun marqueur ne pointe un scénario renommé.

## 5. Vérification finale

- [ ] 5.1 Lancer `just check` et vérifier qu'il est vert.
- [ ] 5.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive couvrir-analyser-annee` dans le dernier commit (tests, dette et
  GAPS ensemble), puis `openspec validate --all --strict`.
