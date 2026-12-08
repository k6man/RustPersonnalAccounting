# Proposition — durcir la traçabilité et aligner la CI sur `just check`

## Why

Trois trous restent dans la chaîne spec → test, tous du même genre : une règle écrite quelque part, et
un contrôle qui ne la vérifie pas.

1. **Le marqueur ne prouve rien sur le test.** `verifier-specs` compte n'importe quel commentaire
   `// spec: …` trouvé dans `crates/` : posé devant une fonction ordinaire, ou devant un test
   `#[ignore]` que la CI ne lance jamais, il « couvre » le scénario. La dette est soldée (250 / 250)
   mais la comptabilité peut être fausse sans qu'un seul test ne tourne.
2. **La CI réécrit `just check` au lieu de l'appeler.** Le workflow tient quatre listes (fmt, clippy,
   tests, traçabilité) qui doivent rester synchronisées avec le `justfile` ; elles ont déjà divergé
   deux fois cette semaine (`--strict` puis `test-scripts` y sont arrivés après le local). Chaque
   ajout à `just check` demande une édition du YAML que rien ne signale quand on l'oublie.
3. **La porte locale ne regarde que le ledger.** `githooks/pre-commit` valide `rledger check` et rien
   d'autre : un marqueur cassé, une spec renommée ou un script de contrôle cassé passent un commit.
   Le contrôle existe (`just check`, CI) mais arrive une étape trop tard.

## What Changes

- `scripts/verifier_specs.py` : un marqueur ne compte que s'il annote une fonction réellement
  testée.
  - Le marqueur est résolu vers sa fonction : attributs au-dessus, attribut entre marqueur et `fn`,
    ou corps du test (le marqueur peut être posé au fil du corps, comme aujourd'hui).
  - Marqueur devant une fonction **sans** `#[test]` → échec « non attaché à un test », listé avec
    `chemin:ligne` ; le scénario redevient non couvert (deux messages, un seul code de sortie).
  - Marqueur devant un test **`#[ignore]`** → échec distinct : le test existe mais ne tourne pas.
  - Un marqueur posé devant un `mod tests {` n'annote aucune fonction → refusé (pas de test
    « englobant » deviné).
  - Le format actuel des 277 marqueurs du dépôt (250 clés distinctes) reste accepté : aucun
    marqueur à réécrire.
- `.github/workflows/ci.yml` : un seul job `check` qui exécute `just check`, avec les outils que la
  recette suppose installés (rustfmt + clippy, `just`, Node 22 et `openspec` 2.3.0, `rledger` 0.25.0
  épinglé, bibliothèques système de `rfd`/`winit`). Les jobs `fmt`, `clippy`, `test`, `tracabilite`
  et `ledger` disparaissent ; `cargo audit` et `cargo deny` restent à part, car ils ne font pas
  partie de `just check` (réseau et advisories, pas de la compilation).
- `githooks/pre-commit` : après le ledger, et seulement dans le dépôt logiciel, `verifier-specs` et
  `test-scripts` tournent quand l'index touche `crates/**/*.rs`, `openspec/**` ou `scripts/*.py`.
  Le hook sert aussi au dépôt du ledger réel (ADR-004), qui n'a ni `scripts/` ni `crates/` : il y
  reste strictement inchangé.
- `AGENTS.md`, `CONTRIBUTING.md`, `openspec/GAPS.md` : la règle du marqueur dit qu'il annote un
  `#[test]` effectif (jamais `#[ignore]`), la description de la CI devient « un job qui rejoue
  `just check` », et le hook est décrit pour ce qu'il fait.

## Capabilities

### New Capabilities

Aucune : rien ne change pour l'utilisateur du logiciel, seulement la porte de validation du dépôt.

### Modified Capabilities

Aucune. D'où `skip_specs: true`.

## Impact

- `scripts/verifier_specs.py`, `scripts/test_verifier_specs.py`, `githooks/pre-commit`,
  `.github/workflows/ci.yml`, `AGENTS.md`, `CONTRIBUTING.md`, `openspec/GAPS.md`.
- Aucun code Rust, aucune spec, aucun scénario touchés ; `justfile` inchangé (`just check` garde sa
  composition, c'est la CI qui s'y aligne).
- Les noms des status checks GitHub changent (`Format`, `Clippy`, `Tests`, `Spécifications et
  traçabilité`, `Ledger` → `just check`) : une protection de branche qui exigerait l'ancien nom
  resterait en attente. À vérifier au premier push, hors de ce change.

## Vérifications prévues

- Dépôt réel : `just verifier-specs` vert, `250 · 250 · 0`, mêmes chiffres qu'avant.
- Un marqueur déplacé devant une fonction ordinaire (dans une copie de travail, restaurée ensuite)
  → échec « non attaché à un test » et scénario listé non couvert ; `cmp` identique après retour.
- Un `#[ignore]` ajouté sous un `#[test]` marqué → échec dédié ; `cmp` identique après retour.
- Cas couverts par `scripts/test_verifier_specs.py` (unittest) : marqueur dans le corps du test,
  marqueur au-dessus de l'attribut, marqueur sans `#[test]`, marqueur sur `#[ignore]`.
- Hook : dépôt factice — un `.rs` modifié sans marqueur est refusé, une modification hors périmètre
  (documentation seule) passe, un dépôt sans `scripts/` (ledger réel) n'est pas touché.
- CI : `ruby -ryaml` relit le YAML (actionlint absent de la machine) ; le job n'a pas tourné sur
  GitHub (aucun push).
- `just check` vert avant chaque commit.
