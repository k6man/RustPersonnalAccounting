# AGENTS.md — instructions pour agents (OpenCode, etc.)

Point d'entrée « reprise à froid » : **ce fichier**, puis `openspec/project.md` (contexte, carte des
capabilities) et `openspec list` (changes ouverts et avancement de leurs `tasks.md`). Décisions
d'architecture : `docs/ADR-00*.md` ; notes techniques sur rustledger : `docs/rustledger-0.25.md`.
Comportements attendus du logiciel : **`openspec/`** (specs par parcours utilisateur et
changes en cours) — voir la section « OpenSpec » plus bas. Ordre de reprise à froid :
`openspec list` (changes ouverts), puis la spec de la capability concernée.

## Documentation — qui lit quoi

- `README.md` : **utilisateurs finaux** — installation depuis les binaires de release,
  lancement, résolution du vrai ledger, description des écrans, format du ledger. Rien
  d'interne n'y a sa place : ni commandes de développement (`just run`, `just check`,
  `cargo test`), ni structure des crates, ni état d'avancement / jalons, ni conventions
  d'implémentation (Decimal, NaiveDate, writers, traçabilité). Un contenu de ce type se
  met ici, dans `CONTRIBUTING.md` ou dans `docs/`.
- `CONTRIBUTING.md` : contributeurs humains — commandes de développement, structure du
  dépôt, reporting.
- `AGENTS.md` (ce fichier) : agents — architecture, pièges, workflow OpenSpec, git et
  release.
- `docs/` : ADR et notes techniques ; `CHANGELOG.md` : versions livrées ; `openspec/` :
  comportements attendus.

### Captures d'écran (README)

Le `README.md` contient un GIF animé (`docs/demo-ecrans.gif`) en en-tête et un
screenshots PNG par écran (`docs/screenshots/NN-nom.png`). **Ces fichiers doivent être
régénérés quand l'affichage du TUI évolue** (nouvel écran, modification de la barre
d'onglets, changement de mise en page, etc.). Méthode de régénération :

1. Compiler : `cargo build -p rpa-gui`
2. Pour chaque écran, recorder avec asciinema (nécessite un pseudo-TTY via `script`) :
   ```sh
   script -q -t 0 /dev/null bash -c '
     asciinema rec --window-size 120x40 \
       -c "timeout 6 env COMPTA_ECRAN=<ecran> ./target/debug/rpa-tui examples/ledger/main.beancount" \
       /tmp/<nom>.cast
   '
   ```
   Écrans valides pour `COMPTA_ECRAN` : `dashboard`, `journal`, `saisie`, `budget`,
   `rapports`, `graphiques`, `git`, `import`, `epargne`.
3. Convertir en GIF puis extraire la dernière frame coalescée :
   ```sh
   agg /tmp/<nom>.cast /tmp/<nom>.gif
   magick /tmp/<nom>.gif -coalesce /tmp/<nom>-coalesced.gif
   magick "/tmp/<nom>-coalesced.gif[$(($(magick identify /tmp/<nom>-coalesced.gif | wc -l) - 1))]" \
     docs/screenshots/<nom>.png
   ```
4. Régénérer le GIF de démo à partir des screenshots :
   ```sh
   magick -delay 200 -loop 0 docs/screenshots/*.png docs/demo-ecrans.gif
   ```

Outils requis : `asciinema`, `agg` (cargo install --git https://github.com/asciinema/agg),
ImageMagick (`magick`).

### Captures d'écran GPUI

Pour l'interface GPUI (mode par défaut de `rpa-gui`), utiliser le script :
```sh
./scripts/capture-screenshot.sh <nom_fichier>.png
```
Le script compile, lance l'app GPUI, attend 3 s, capture l'écran via `screencapture`,
puis tue l'app. Pour crops la fenêtre GPUI (1000x800 centrée) :
```sh
magick <nom>.png -crop 1000x800+250+100 <nom>-cropped.png
```

### Skills GPUI (gpui-kit)

Les guides de gpui-kit sont dans `docs/gpui-kit/` :
- `SKILL.md` : guide principal gpui-kit
- `references/coding-guides.md` : guides de codage (architecture, state, events, etc.)
- `references/conventions.md` : conventions de nommage et structure
- `references/recipes.md` : recettes testées
- `design-guides.md` : guides de design
- `getting-started.md` : démarrage rapide

**Règles non négociables pour le code GPUI :**
- Une seule dépendance : `gpui-kit` (pas gpui + gpui-component séparés)
- Ne jamais inventer une API — toujours vérifier dans le code source
- Framework owns behavior, application owns presentation
- Stable identity : ElementId dérivés du domaine, pas d'index de liste

Source : https://github.com/longbridge/gpui-kit/tree/main/skills

## Commandes de validation

`just check` est **obligatoire avant chaque commit**. Les autres commandes servent au
diagnostic ciblé.

```sh
just check          # fmt-check + clippy -D warnings + cargo test --workspace + rledger check
                    # + openspec validate --strict + verifier-specs + test-scripts + actionlint
just run            # TUI (cargo run -p rpa-gui)
cargo test -p rpa-gui --test gui_tui                # tous les tests TUI
cargo test -p rpa-gui --test budget_gui grille_2026 # un seul test
cargo run -q -p rpa-core --bin rpa -- check examples/ledger/main.beancount  # repli si rledger absent
openspec validate --all --strict   # specs et changes valides (contrôle de forme uniquement)
just verifier-specs # traçabilité spec → test (déjà dans `just check`)
just workflows      # syntaxe et expressions `${{ … }}` des workflows (actionlint, brew install)
```

- Clippy et tests doivent être verts avec `-D warnings` ; `unsafe_code = "forbid"` (lints workspace).
- **`just setup` à faire après un clone** : active `githooks/` (pre-commit valide le ledger et,
  dans ce dépôt, la traçabilité spec → test dès que `crates/`, `openspec/` ou `scripts/` bougent).
- CI (`.github/workflows/ci.yml`) rejoue **`just check`** dans un seul job — mêmes recettes, mêmes
  versions d'outils (`openspec` 2.3.0, `rledger` 0.25.0, `actionlint` 1.7.12) — puis `cargo audit` et `cargo deny` sur
  main/develop, que `just check` n'exécute pas (réseau, base d'advisories). `cargo audit` tourne avec
  `--deny warnings` : une version yankée de crates.io fait échouer le job (cargo-deny ne la voit pas). Le workflow tourne en
  `contents: read`, annule l'exécution précédente de la même branche ou PR (`concurrency`) et
  plafonne chaque job (`timeout-minutes` : 30 pour `just check`, 10 pour les audits).

## OpenSpec — comportements attendus et changes

L'état d'avancement vit dans les `tasks.md` cochés de `openspec/changes/<id>/` ;
`openspec/specs/` dit **ce que le logiciel doit faire** ; l'historique est dans `git log` ;
les décisions d'architecture sont dans `docs/`. **Ne recréez pas de fichier de suivi parallèle.**

- `openspec/project.md` : contexte, conventions, carte parcours → capability → crate.
- `openspec/specs/<capability>/spec.md` : 12 capabilities **par parcours utilisateur** — ouvrir-ledger,
  naviguer-application, consulter-tableau-de-bord, parcourir-journal, saisir-transaction,
  garantir-integrite-ecritures, piloter-budget, analyser-annee, valider-et-versionner,
  regler-application, importer-releve, epargne-allocations. Reconstruites à partir du code
  (backfill) : elles décrivent le comportement **actuel**, pas forcément l'intention d'origine.
- `openspec/changes/<id>/` : évolutions proposées (`proposal.md`, `tasks.md`, deltas de specs).
- `openspec/GAPS.md` : écarts connus entre specs, code et documentation — à traiter, pas à ignorer.
- Si un bloc géré par OpenSpec (balises `<!-- OPENSPEC:START -->` … `<!-- OPENSPEC:END -->`) est présent
  dans ce fichier, il est réécrit par `openspec update` : ne l'éditez pas, ajoutez les règles en dehors.

### Quand un change est obligatoire (avant d'écrire du code)

- Nouvelle capacité ou nouveau comportement visible de l'utilisateur.
- Modification d'un comportement existant, y compris une règle de validation ou d'écriture.
- Changement du format du ledger écrit, des fichiers de budget ou du TOML de préférences.
- Tout ce qui touche `garantir-integrite-ecritures`.

Pas de change : correction d'un bug qui rétablit un comportement **déjà spécifié** (ajoutez le test de
non-régression), refactor sans effet observable, typos / commentaires / docs, tests seuls, mise à jour
de dépendance sans effet de comportement. **En cas de doute, ouvrez un change.**

### Workflow

1. `openspec list` et `openspec list --specs` ; `openspec show <capability>` pour une spec.
2. Proposer : créer `openspec/changes/<id>/` (`<id>` en kebab-case, descriptif) avec `proposal.md`,
   `tasks.md` et les deltas de specs. **S'arrêter et demander la relecture humaine : ne pas coder
   tant que le change n'est pas approuvé.**
3. Implémenter les tâches de `tasks.md` dans l'ordre, les cocher au fur et à mesure, `just check` à chaque étape.
4. Archiver : `just archiver <id>` — refuse tant qu'une tâche de `tasks.md` n'est pas cochée,
   lance `openspec archive <id>` (fusionne les deltas dans `specs/`), puis
   `openspec validate --all --strict`.

### Format des specs (le validateur est strict)

- `### Requirement: <nom>` suivi d'une phrase contenant **SHALL** ou **MUST** ; au moins un
  `#### Scenario: <nom>` par requirement, écrit en `- **WHEN** …` / `- **THEN** …` (`AND` possible).
- Mots-clés structurels en anglais (Requirement, Scenario, WHEN, THEN, SHALL, MUST, ADDED, MODIFIED,
  REMOVED) ; le contenu est en français, comme le reste du dépôt.
- Dans un delta, `## MODIFIED Requirements` recopie le requirement **complet**, avec **tous** ses
  scénarios : un scénario omis disparaît à l'archive.
- Un requirement = un comportement vérifiable. Pas de détail d'implémentation (noms de fonctions, de
  crates) : il va dans `design.md` ou dans `openspec/project.md`.

### Cohérence specs ↔ code ↔ tests

- Ne modifiez pas `openspec/specs/` à la main pour « faire coller » : un écart est soit un bug du code,
  soit une spec fausse. Dans les deux cas, ouvrez un change (le delta corrige la spec ou la tâche
  corrige le code).
- Chaque `#### Scenario` doit avoir un test. Convention : un commentaire
  `// spec: <capability>/<Requirement>/<Scenario>` sur le test (au-dessus de `#[test]`, entre
  l'attribut et `fn`, ou au fil du corps du test). `just verifier-specs` (dans `just check` et dans
  `githooks/pre-commit`) échoue sur un scénario sans marqueur, sur un marqueur qui n'annote aucun
  `#[test]` (fonction ordinaire, `mod`), sur un marqueur posé sur un test `#[ignore]` — qui ne
  tourne jamais — ou désactivé par `#[cfg(any())]`, sur une entrée dans `openspec/specs-tests-non-couverts.txt` et sur un marqueur
  qui ne correspond à aucun scénario.
  La dette de traçabilité est soldée : la liste est close, toute entrée est une régression —
  on ajoute le marqueur `// spec: …`, jamais une ligne dans le fichier.
- `garantir-integrite-ecritures` est transversale : tout nouveau chemin d'écriture (import, nouvelle
  vue) passe par les writers existants et respecte ses scénarios.
- Les conventions non négociables ci-dessous (Decimal, dates, langue, rustledger épinglé) s'appliquent
  aussi aux changes et à leur code.

## Le ledger d'exemple vs le vrai ledger du foyer

- **`examples/ledger/`** (données **fictives**) est le ledger de **recette** du
  logiciel : validé par `rledger check` en CI, recopié en scratch par les tests,
  jamais édité à la main hors writer. Ce n'est **pas** la comptabilité réelle —
  uniquement des données fictives.
- **Le vrai ledger du foyer vit hors du dépôt** : dépôt git **séparé**
  (ADR-004), `main.beancount` à sa racine. Il est désigné par la chaîne de
  résolution `rpa-core::resolution` : argument CLI > `RPA_LEDGER` >
  champ `chemin_ledger` de `~/.config/RustPersonnalAccounting/config.toml` > repli
  sur l'exemple avec badge. Après création de ce dépôt :
  `just setup-ledger <dossier-du-ledger>` attache une fois pour toutes le
  hook `pre-commit` commun (le hook auto-détecte le point d'entrée dans le
  dépôt où on committe).
- `examples/ledger/main.beancount` (options + includes globs) : **jamais édité par les outils**, sauf
  l'ajout d'un include budget, allocations ou année de transactions (première écriture d'une année
  non couverte par les globs). Une directive par ligne dans `examples/ledger/budgets/AAAA.beancount`.
- Toute écriture passe par les writers de `rpa-core` / `rpa-budget` :
  copie scratch + pré-validation + écriture atomique (tmp + rename) + blocs canoniques
  déterministes (diffs git propres). Ne réinventez pas ce chemin.
- Les tests ne touchent **jamais à l'exemple du dépôt** : chaque suite d'intégration recopie le
  ledger dans un scratch temporaire via `tests/common/mod.rs` (suffixed par un compteur
  atomique — la résolution de l'horloge macOS ne suffit pas pour des tests parallèles).
- `examples/ledger/transactions/AAAA/MM.beancount` : un fichier par mois ; assertions de contrôle
  au 2026-04-01 (CC = 6877.39) dans le ledger d'exemple.

## Conventions non négociables

- **Montants** : `rust_decimal::Decimal` de bout en bout — jamais `f64` pour une somme,
  `Decimal::try_from(f64)` à la frontière d'un tracé si nécessaire.
- **Dates** : `rustledger_core::NaiveDate` (jiff) — pas de chrono.
- **Langue** : code, commentaires, UI, comptes en français, sans accents dans les
  identifiants (`Expenses:Alimentation:Courses`).
- **rustledger épinglé exactement `=0.25.0`** : l'API publiée diverge du dépôt `main`
  (ex. `BookingEngine::apply`, `Span` aux champs privés → `start()`/`end()`,
  `Transaction::tags()`/`set_tags` au lieu de champs, `Commit::summary()`
  → `Result<Option>` côté git2). En cas de doute, lisez les sources dans
  `~/.cargo/registry/src/…/rustledger-*-0.25.0/`, pas la doc du dépôt. Écarts
  documentés dans `docs/rustledger-0.25.md` ; ne `cargo update` pas sans lecture du CHANGELOG.
  Le CLI `rledger` de la CI est épinglé sur la **même** version que les
  bibliothèques (`cargo binstall rustledger@0.25.0`) : non épinglé, il suit les
  publications amont et casse `rledger check` sans qu'aucune ligne du dépôt n'ait
  bougé. Depuis la 0.25.0, une ligne `#` seule est une erreur de parse : écrire
  `# ` (avec l'espace) ou une ligne vide. Ces crates imposent **jiff 1.x** (le
  workspace suit, sinon deux jiff dans l'arbre désaccordent les types de date) :
  `jiff::Zoned` y devient `ZonedDateTime`.

## Architecture (ce que les noms de fichiers ne disent pas)

- `crates/rpa-core` : wrapper rustledger — `Snapshot::load` (balances/validation)
  + writer transactionnel (`append_transaction`, `replace_transaction`, `remove_transaction`,
  `monthly_file`) + binaire `rpa` (hook pre-commit).
- `crates/rpa-budget` : logique budgétaire **pure** (`BudgetGrid`,
  `RolloverSeries`, `duplicate_year`, `writer::set_cell` / `set_comment` / `write_year`,
  commentaires). Tout testé sans GUI ; la comparaison budget vs réel se calcule dans
  `rpa-gui/src/viewmodel.rs`.
- `crates/rpa-git` : git2 (libgit2, pas de binaire git). **Un commit via libgit2
  n'exécute pas le hook pre-commit** → la validation du ledger est reproduite côté app
  (ADR-002). Les chemins du statut sont relatifs à la **racine du dépôt**.
- `crates/rpa-gui` (binaire `rpa-tui`) : **TUI ratatui plein écran**
  (une seule « fenêtre » terminal, pas d'egui). Le worker (`worker.rs`) fait
  **tout** le chargement/l'écriture dans un thread dédié via
  `Command`/`LoadOutcome` (mpsc) ; la boucle de `App::run` ne fait que
  rendu + événements. Les vues (`views/`) sont de la présentation pure —
  calculs dans `viewmodel.rs` (UiData en `Arc`), dans les modules purs
  (`saisie.rs`) ou dans les autres crates. Pas de logique métier dans les
  vues. Watcher `notify` → Reload (débounce 250 ms).
- **Écran unique à onglets** : `ecran_actif` dans `app.rs` (index dans
  `Onglet::TOUS`), Ctrl+1..9 **ou F1..F9** dans la barre du haut ; **Esc = retour au
  Tableau de bord, jamais quitter** (`q`/Ctrl+C quittent) ; flash en bas
  d'écran (succès 4 s, erreur persistante) ; modale de confirmation de
  suppression. La souris passe par les **zones cliquables enregistrées au
  rendu** (`zones_cliquables: Vec<(Rect, ActionClique)>`) — jamais de
  coordonnées magiques. `COMPTA_ECRAN=<ecran>` ouvre seulement l'écran
  demandé (affordance de test/captures).
- Préférences app (chemin du vrai ledger, rollover par famille) :
  `~/.config/RustPersonnalAccounting/config.toml`, **jamais dans le ledger**.

## Pièges ratatui 0.26 / crossterm 0.27

- **`KeyEventKind::Press` filtré** dans `App::run` : sans filtre, les
  terminaux/OS qui émettent Press+Release traitent chaque touche deux fois.
- **Routing clavier par priorité** : modale de confirmation > Ctrl+1..9 /
  F1..F9 > écran actif > commandes globales. `q` et Ctrl+C priment sur
  l'écran sauf saisie de texte active (champs texte de la Saisie, message Git,
  filtre Journal, éditions Budget/Épargne, champ fichier/correction Import) ;
  sur Git, le bouton Commit ne capture pas `q`. Pour `r`/`l`/`n`, une commande locale de l'écran prime sur
  la globale (Journal : `r` filtres, `l` panneau ; Git : `r` statut ; Import :
  `r` profils, `l` profil suivant ; Épargne : `n` enveloppe). Les éditeurs
  (posting, cellule budgétaire) consomment **toutes** les touches — les
  lettres r/l/e/x y sont du texte.
- **Colonnes de `Table`** : le `column_spacing` est soustrait **avant** la
  répartition (vérifié dans les sources épinglées 0.26.3,
  `widgets/table/table.rs`) ; pour une grille large →
  `Constraint::Percentage` (jamais des `Length` figés : ≈161 colonnes
  mettaient Total/Écart hors écran dès 120) + cellules compactes — le clip
  droit perd d'abord les décimales, dégradation gracieuse.
- **Focus des champs** : `champ_actif` est la seule source de vérité,
  `sync_focus` appelé au rendu — les TextInput ne conservent pas le focus
  entre deux dessins.
- **Tests de rendu** : `TestBackend` + lecture du buffer
  (`backend.buffer().content()`), helper `render_safe` dans
  `tests/gui_tui.rs`. Le fixture doit contenir des lignes réelles (une
  grille vide rend « Aucune ligne… » et le test passe à côté de son objet)
  ; en cas d'échec, afficher le buffer dans le message (`{texte:?}`).
- ratatui n'est pas seul épinglé : **ratatui « 0.26 »** (0.26.3 résolu),
  crossterm 0.27 — lisez les sources dans
  `~/.cargo/registry/src/…/ratatui-0.26.3/` plutôt que la doc du dépôt.
- **Explorateur de fichiers** (écran Import) : `ratatui-explorer` **`=0.1.1`** —
  0.1.1 est la dernière version qui dépend de ratatui 0.26 (0.1.2+ exigent
  0.28+). Le `widget()` est rendu en superposition (`Clear` + zone centrée),
  la navigation est déléguée à `handle(&Event)`, Entrée (choisir/descendre) et
  Échap (refermer) sont gérées par la vue. `rfd` ne sert plus qu'au choix du
  `main.beancount`.

## Git

- Branche de travail : `develop` (le travail courant est committé là, specs et
  `tasks.md` à jour dans le même commit) ; `develop` reste la branche d'intégration, les
  releases partent de `main`.
- Release (dernier exemple : `v0.2.2`) :
  1. bump de version — `[workspace.package] version` dans `Cargo.toml` (les crates héritent),
     `Cargo.lock`, et section `## [x.y.z] — AAAA-MM-JJ` du `CHANGELOG.md` avec ses liens de
     comparaison ; `just check` vert ; commit sur `develop` ;
  2. `main` en `--ff-only` depuis `develop`, puis tag **annoté** `vX.Y.Z` sur `main` ;
  3. `git push origin develop main vX.Y.Z` : le tag `v*` déclenche
     `.github/workflows/release.yml`, qui compile `rpa` et `rpa-tui` (Linux x86_64, macOS
     arm64/x86_64), joint les archives + `SHA256SUMS` à la release et la marque Latest.
- `rpa --version` lit `env!("CARGO_PKG_VERSION")` : le bump de `Cargo.toml` précède toujours
  le tag, aucune version n'est écrite en dur.
- Workflow de release : jobs macOS sur `macos-15` (image arm64, cross-compile des deux
  cibles) ; `macos-14` a été retiré par GitHub le 2 novembre 2026 et les jobs étaient
  annulés à l'allocation. Si un tag part sur un commit défectueux, on repooint le tag
  (`git tag -f` + `push --force`) tant que la release n'a pas été largement consommée,
  plutôt que de publier une version de plus.
- Outils `gh` : `gh release view` n'expose pas `isLatest` (utiliser
  `gh api repos/<owner>/<repo>/releases/latest --jq .tag_name`) ; `gh release download`
  exige `-R <owner>/<repo>` hors du dépôt.
- Un change : proposal, tasks et deltas de specs committés **avant** le code ; `just archiver <id>`
  dans le dernier commit du change, avec ses `tasks.md` cochés. Message : `Change <id> — <titre>`.
- Message type pour le ledger : `ledger: AAAA-MM — saisie/édition (N fichiers)`
  (`rpa_git::suggere_message`).

## Licence

GPL-3.0-only (dérivé au sens linking de rustledger, GPL-3.0) — ADR-001. Ne remplacez pas
la licence et n'ajoutez pas de dépendance GPL-incompatible.
