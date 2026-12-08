# Tasks — durcir la traçabilité et aligner la CI sur `just check`

## 1. Marqueur attaché à un test réel

- [ ] 1.1 `verifier_specs.py` : résoudre chaque marqueur vers sa fonction (attributs au-dessus, entre le marqueur et `fn`, ou corps du test) ; un `mod` ou une fonction ordinaire n'annote aucun test.
- [ ] 1.2 Catégories d'échec distinctes et listées avec `chemin:ligne` : marqueur devant un `#[ignore]`, marqueur sans `#[test]` ; le scénario compte alors comme non couvert.
- [ ] 1.3 Docstring du script mise à jour (ce qui compte comme couverture, ce qui est refusé).
- [ ] 1.4 `scripts/test_verifier_specs.py` : marqueur dans le corps du test (accepté), marqueur au-dessus de l'attribut (accepté), marqueur devant `fn` ordinaire (refusé), marqueur sur `#[ignore]` (refusé).

## 2. CI : un seul job qui rejoue `just check`

- [ ] 2.1 Remplacer les jobs `fmt`, `clippy`, `test`, `tracabilite`, `ledger` par un job `check` : rustfmt + clippy, bibliothèques système, `just`, Node 22 + `openspec` 2.3.0, `rledger` 0.25.0, puis `just check`.
- [ ] 2.2 Garder `cargo-audit` et `cargo-deny` en jobs séparés (hors `just check`), commentaires inclus.
- [ ] 2.3 Commenter le choix : une seule porte, plus de liste YAML à synchroniser avec le `justfile` ; et le changement de nom des status checks.

## 3. Garde locale : pre-commit

- [ ] 3.1 `githooks/pre-commit` : exécuter `verifier-specs` et `test-scripts` quand l'index touche `crates/**/*.rs`, `openspec/**` ou `scripts/*.py`, uniquement si `scripts/verifier_specs.py` existe (dépôt logiciel, jamais le dépôt du ledger réel).
- [ ] 3.2 Le hook reste inchangé pour le ledger : un commit sans `.beancount` ni fichier du périmètre ne lance rien ; message clair si `python3` manque.

## 4. Documentation

- [ ] 4.1 `AGENTS.md` : marqueur = `#[test]` effectif (jamais `#[ignore]`), `just check`/CI en un seul job, hook décrit.
- [ ] 4.2 `CONTRIBUTING.md` : la ligne `just check` reflète la recette réelle (`--strict`, `test-scripts`) et le hook couvre la traçabilité.
- [ ] 4.3 `openspec/GAPS.md` : entrée d'historique datée.

## 5. Preuves

- [ ] 5.1 `just verifier-specs` vert, `250 · 250 · 0` (aucun des 277 marqueurs à réécrire).
- [ ] 5.2 Marqueur déplacé devant une fonction ordinaire → échec « non attaché » + scénario non couvert ; sauvegarde et `cmp` après restauration.
- [ ] 5.3 `#[ignore]` ajouté sous un test marqué → échec dédié ; `cmp` après restauration.
- [ ] 5.4 `just test-scripts` vert avec les nouveaux cas.
- [ ] 5.5 Hook éprouvé dans un dépôt factice : `.rs` sans marqueur refusé, documentation seule acceptée, dépôt sans `scripts/` non touché.
- [ ] 5.6 YAML relu (`ruby -ryaml`), `just check` vert, `openspec validate --all --strict` vert.

## Workflow follow-up

- Archiver avec `openspec archive durcir-tracabilite-et-ci` dans le dernier commit, puis relancer
  `openspec validate --all --strict`.
