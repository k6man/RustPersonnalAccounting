# Changelog

Ce fichier est rédigé selon le **Keep a Changelog** en français. Chaque version
est claire et concrète : grands changements d'architecture, pas de
mises à jour des dépendances.

> **Versionnement** : version **0.4.0** au `Cargo.toml` (`[workspace.package]`),
> **non publiée** sur crates.io (pas de metadata de publication dans ce dépôt).
> La licence est GPL‑3.0‑only (ADR‑001).

## [Unreleased]

## [0.4.0] — 2026-12-28

### Added

- **`rpa-tui --version`** : le binaire TUI expose désormais `--version`, qui
  affiche `rpa-tui <version>` via `env!("CARGO_PKG_VERSION")` et sort en 0 sans
  initialiser le terminal ni résoudre de ledger. Tout argument supplémentaire
  est un usage invalide (code 2). Le requirement « Version du binaire » de
  `valider-et-versionner` couvre désormais les deux binaires.
- **`cargo install --git`** : la racine du workspace devient un package avec
  `[package]` + `[[bin]]` pointant vers les sources des binaires existants.
  `cargo install --git https://github.com/k6man/RustPersonnalAccounting`
  installe alors les deux binaires `rpa` et `rpa-tui`. Les dépendances
  orphelines (`anyhow`, `rpa-budget`, `rpa-git` en workspace) sont supprimées.

## [0.3.0] — 2026-12-28

### Added

- **Import réel éprouvé** : les neuf profils livrés importent leurs fixtures
  CSV/OFX, écrivent dans un ledger scratch, rechargent les soldes et marquent
  les doublons au réimport. Test E2E `import_reel` durci (exige `rledger`
  0.25.0 en CI, vérifie la résolution de l'`importers.toml`).
- **FITID OFX conservés** : l'identifiant fourni par la banque est lu depuis
  les liens `^…` de l'en-tête d'extraction et porté jusqu'au ledger écrit.
  Le doublon au réimport tranche par le FITID, pas par le libellé.
- **Métadonnées et commentaires de posting conservés** : `PostingVue` et
  `PostingOrigine` transportent les métadonnées et commentaires, rejoués à
  l'identique tant que le compte et le montant n'ont pas bougé.
- **Traçabilité spec → test complète** : 250 scénarios, 250 marqueurs,
  dette soldée. `just verifier-specs` refuse toute entrée dans la liste de
  dette (fichier figé à son en-tête).
- **Couverture de code en CI** : job dédié `cargo-llvm-cov` (épinglé 0.6.17),
  seuil de 80 % sur les lignes (`--fail-under-lines 80`), rapport LCOV en
  artefact. Recette locale `just coverage`.
- **Captures d'écran** : GIF animé des 9 écrans en en-tête du README et un
  screenshots PNG par écran dans la section « Les écrans ». Procédure de
  régénération documentée dans `AGENTS.md`.

### Changed

- **CI durcie** : `cargo audit --deny warnings` (une version yankée fait
  échouer le job), `actionlint` relit les workflows en local, annotations
  GitHub, annulation des exécutions obsolètes (`concurrency`), droits en
  lecture (`contents: read`), délais bornés (`timeout-minutes`). Actions
  passées en v7 (checkout, setup-node, upload/download-artifact).
- **Specs validées en mode strict** en local (`just check`) et en CI.
- **Recette `just archiver <id>`** : refuse tant qu'une tâche n'est pas
  cochée, lance `openspec archive` puis `openspec validate --all --strict`.
- **Dépendances** : `serde` 1.0.230 (la 1.0.229 est yankée),
  `serde_json` 1.0.157 (lève les RUSTSEC de la 1.0.154).

### Fixed

- **Import** : replis explicites vers `Expenses:Divers` / `Income:Autres`
  pour les neuf profils, comptes techniques du dictionnaire marchand
  `rledger` 0.25 ouverts, `Expenses:Unknown` / `Income:Unknown` pour les
  replis OFX. `Command::Importer` ne lance plus `rledger` hors du runtime
  Tokio.
- **Écritures** : lot d'import atomique (`append_transactions` tout ou
  rien), include d'année ajouté dans la même mutation atomique que le
  fichier mensuel quand une année n'est pas encore couverte.
- **Budget** : exactitude des chiffres à l'édition, commentaires multi-
  lignes, rollover en dépassement, prorata mi-mois.
- **Clippy** : module `tests` de `views/graphiques.rs` déplacé en fin de
  fichier (`items_after_test_module`).

## [0.2.2] — 2026-12-06

### Changed

- **Moteur beancount** : passage à rustledger 0.25.0, bibliothèques et CLI
  `rledger` épinglés sur la même version (`jiff` suit en 1.x). Effet sur les
  ledgers : une ligne `#` seule n'est plus un commentaire mais une erreur de
  parse — écrire `# ` (avec l'espace) ou une ligne vide.

## [0.2.1] — 2026-12-05

### Added

- **CLI `rpa`** : `--version` affiche la version du workspace (`rpa 0.2.1`) et
  sort en 0 sans charger de ledger ; tout argument supplémentaire est un usage
  invalide.
- **Releases** : le workflow `release.yml` compile et joint les binaires `rpa`
  et `rpa-tui` (Linux x86_64, macOS arm64/x86_64) plus un `SHA256SUMS` aux
  releases des tags `v*`.

## [0.2.0] — 2026-12-05

### Added

- **Import bancaire** : écran complet (choix du relevé dans un explorateur
  ratatui intégré, profil d'import par défaut configurable en TOML),
  conversion du CSV en brouillons Beancount éditables, correction du compte de
  contrepartie, écriture atomique du relevé et de l'include d'année.
- **Épargne / Allocations** (Ctrl+9) : épargne disponible, enveloppes
  d'objectifs (`custom "allocation"`), reste non alloué, épargne bloquée
  présentée à part ; édition inline, création, suppression avec confirmation,
  toutes via le writer atomique du ledger (include ajouté si nécessaire).
- **Budget** : part propre des groupes, devise et proratisation préservées à
  l'édition, diff de confirmation avant écriture, commentaires de lignes
  budgétaires lus et écrits dans le ledger.
- **Journal** : filtres et pagination, bornes à la frappe, navigation clavier
  et sélection à la souris.
- **CLI `rpa`** : `balances --date AAAA-MM-JJ`, arguments dans n'importe quel
  ordre, avertissements hors du code de sortie.
- **Specs exécutables** : OpenSpec (12 capabilities par parcours utilisateur)
  et traçabilité `// spec: <capability>/<Requirement>/<Scenario>` vérifiée par
  `just check` — 189 scénarios, 103 couverts, dette listée et strictement
  décroissante.

### Changed

- **Renommage des crates** : `household-core`, `household-budget`,
  `household-git`, `household-gui` deviennent `rpa-core`, `rpa-budget`,
  `rpa-git`, `rpa-gui`.
- **Renommage des binaires** : `household-cli` devient `rpa`, `compta-foyer`
  devient `rpa-tui`. Aucun alias de compatibilité.
- **Préférences (cassant)** : `~/.config/compta-foyer.toml` devient
  `~/.config/RustPersonnalAccounting/config.toml`, sans migration
  automatique — déplacer le fichier ou repasser par la TUI.
- **Writer** : un patch par cible, espacement canonique, verrou plus sûr,
  include d'année ajouté quand une transaction sort des globs.
- **Écran Git** : historique filtré sur le ledger, conflits signalés, message
  de commit suggéré plus robuste.

### Fixed

- Revue de code : suppression filtrée du journal et avertissements qui
  polluaient le code de sortie de la CLI.
- Import : postings élidés, en-têtes à deux chaînes, écran inutilisable,
  Échap qui ne revenait pas au tableau de bord, brouillons non modifiables.
- Épargne : montant d'enveloppe à la virgule, valeur négative refusée, saisie
  réellement prise en compte.
- Écritures : montants alignés, `ensure_include` trié par année, posting
  d'équilibrage à `0.00 EUR` supprimé, fermeture du canal worker plus ignorée.
- CLI : `--date` n'accepte plus que la forme séparée et refuse explicitement
  `--date=…`.

### Removed

- Le terme `household` disparaît du code et de la documentation (hors archives
  OpenSpec et texte de la licence) : plus de binaire `household-cli`, plus de
  crate `household-*`, plus de `compta-foyer` (le binaire de la TUI est
  `rpa-tui`).

## [0.1.0] — 2026-11-07

### Added

- **Versionnement + git** : `rpa-core` (wrapper rustledger, load/snapshot/
  resolution/writers atomiques), `rpa-budget` (grille, rollover,
  duplication d'année), `rpa-git` (git2 statut/commit/historique),
  `rpa-gui` (ratatui/crossterm vue applicatif + worker + vues).
- **Ledger** : `examples/ledger/main.beancount` + budgets (Fava `custom
  budget`), validation par `rledger check` en CI.
- **GUI** : tableau de bord (soldes, plafonds à 3 états, patrimoine, budget),
  journal (saisie, double-clic édition, suppression par empreinte), éditeur de
  budget postes × 12 mois (hierarchique repliable, confirmation du diff,
  duplication d'année N+1, rollover par famille), rapports (dépenses par
  catégorie × mois, N vs N−1, épargne), graphiques (barres/cascade/bars),
  onglets Git (status/diff/commit suggéré/historique).
- **Architecture** : ADR‑001 (rustledger GPL‑3.0), ADR‑002 (validation app
  via libgit2), ADR‑003 (budget Fava), ADR‑004 (ledger vrai hors dépôt).
- **Mise en production** : CI (fmt/clippy/test/ledger/cargo-audit/cargo-deny),
  hook `pre-commit` de validation ledger, `justfile` de validation,
  `deny.toml`, conventions (Decimal bout en bout, NaiveDate, langues françaises).
- **Documentation publique** : README, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY,
  THIRD_PARTY_LICENSES.

[Unreleased]: https://github.com/k6man/RustPersonnalAccounting/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/k6man/RustPersonnalAccounting/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/k6man/RustPersonnalAccounting/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/k6man/RustPersonnalAccounting/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/k6man/RustPersonnalAccounting/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/k6man/RustPersonnalAccounting/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/k6man/RustPersonnalAccounting/releases/tag/v0.1.0
