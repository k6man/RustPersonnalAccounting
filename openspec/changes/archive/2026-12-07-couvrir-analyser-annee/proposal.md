# Proposition — couvrir le parcours Analyse de l'année

## Why

`analyser-annee` porte 6 des 13 scénarios encore sans marqueur, tous sur des calculs que personne ne
relit : agrégation des catégories, série N−1, identité de la cascade, regroupement « Autres » et
navigation entre mini-onglets. Ce sont les chiffres que l'utilisateur lit pour arbitrer son année :
une catégorie mal découpée ou des intérêts comptés deux fois faussent tout l'écran sans qu'aucun test
ne bronche.

L'audit du code montre que les comportements existent : `categorie_de` découpe sur deux segments,
`rapports` n'expose `depenses_annee_precedente` que si N−1 a des dépenses, `repartition` regroupe
au-delà de huit catégories, `cascade` sépare la variation d'épargne de l'identité comptable, et
`UiState::onglet_suivant` borne les trois mini-onglets. Mais deux de ces fonctions sont privées et
n'ont aucun test, la cascade n'est vérifiée que globalement sur le ledger d'exemple (rien n'isole le
cas « intérêts crédités »), le test des mini-onglets ne vérifie que l'indice d'état (pas que le
graphique affiché change), et la cohérence budget vs réel est vérifiée sur le vecteur partagé, jamais
sur les deux rendus.

## What Changes

- Poser les marqueurs sur les tests existants qui couvrent déjà le scénario :
  - `Agrégats du rapport annuel/Aucune transaction l'an dernier` —
    `rapports_comparaison_n_vs_n1_absente_ou_presente_selon_les_donnees` (`tests/rapports_git.rs`)
    calcule 2025 depuis le ledger réel, constate des dépenses nulles et `depenses_annee_precedente`
    à `None`.
- Écrire les tests manquants :
  - `Agrégats du rapport annuel/Catégorie à un seul segment` : test unitaire dans `viewmodel.rs` sur
    `categorie_de` (privée, pure) — `Expenses:Divers` reste entier, `Expenses:Alimentation:Courses`
    se réduit à `Expenses:Alimentation`.
  - `Répartition des dépenses/Plus de huit catégories` : test unitaire sur `repartition` (privée,
    pure) avec 10 catégories — 9 lignes, top 8 décroissant, dernière ligne
    `Autres (2 postes)`, somme inchangée.
  - `Cascade annuelle/Pas de double compte` : ledger synthétique dans `tests/graphes.rs` (salaire,
    intérêts crédités sur `Assets:Epargne:*`, dépense) — les intérêts n'apparaissent qu'une fois
    dans les revenus, l'épargne reste la barre d'information séparée, et l'identité
    `revenus − dépenses = Δ patrimoine` tient alors qu'`épargne` ajoutée la casserait.
  - `Budget vs réel groupé/Cohérence des écrans` : test de rendu (`tests/gui_tui.rs`) qui dessine la
    carte du tableau de bord et le mini-onglet « Budget vs réel » des graphiques sur les mêmes
    données et compare l'ordre des postes réellement affichés.
- Renforcer le test existant des mini-onglets :
  - `Mini-onglets des graphiques/Onglet suivant` : `graphiques_bascule_onglets` passe par
    `graphiques::on_key` (← / →, les touches que l'application route) au lieu d'appeler les méthodes
    d'état directement, et vérifie que le bloc affiché change (titre « Répartition des dépenses »,
    « Cascade annuelle », « Budget vs réel »), y compris la borne haute et le retour.
- Régénérer `openspec/specs-tests-non-couverts.txt` : dette 13 → 7, et mettre les compteurs de
  `GAPS.md` à jour (250 · 243 · 7).
- Si un test nouveau échoue, le comportement spécifié est absent : corriger le code dans ce même
  change et le consigner dans `GAPS.md`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : les six scénarios décrivent du comportement déjà implémenté (specs issues du backfill).
Les seules modifications de production envisagées dépendent du résultat des tests — un correctif
éventuel de la cohérence des deux rendus — et ne changent pas la spec. D'où `skip_specs: true`.

## Impact

- `crates/rpa-gui/src/viewmodel.rs` : module de tests unitaires pour `categorie_de` et `repartition`
  (aucun changement de production attendu).
- `crates/rpa-gui/tests/graphes.rs` : cascade sans double compte sur ledger synthétique.
- `crates/rpa-gui/tests/gui_tui.rs` : cohérence des deux rendus budget vs réel, mini-onglets pilotés
  au clavier et vérifiés au rendu.
- `crates/rpa-gui/tests/rapports_git.rs` : marqueur sur le test N−1 existant.
- `openspec/specs-tests-non-couverts.txt`, `openspec/GAPS.md` (compteurs 237 · 13 → 243 · 7).
- Aucune spec modifiée, aucun format de fichier touché, aucune I/O nouvelle en production.
