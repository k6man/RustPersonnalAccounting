# Contributions

Merci d'avoir voulu contribuer. Ce projet suit une **workflow très rigoureux** :
tout sujet de conception est traité comme une décision d'architecture (voir
`docs/` — ADR). Les contributions doivent donc respecter les **conventions**
fixées en
`AGENTS.md` et le **ledger** géré par `examples/ledger/` (données fictives,
recette, jamais éditées par des outils).

## Avant de coder

- **Comprendre l'état du projet** : lisez d'abord `AGENTS.md`, puis `openspec/`
  (specs et changes en cours). Les décisions d'architecture sont dans `docs/` (ADR).
- **Ne pas inventer** : si une API, un flag ou une dépendance n'est pas
  documentée, lisez le code / le Cargo.lock / `docs/rustledger-0.25.md` — ne la fictions pas.

## Commande de validation (obligatoires avant chaque commit)

```sh
just check          # fmt-check + clippy -D warnings + cargo test --workspace + rledger check
                    # + openspec validate --strict + verifier-specs + test-scripts + actionlint
                    # (actionlint s'installe avec brew install actionlint)
just run            # TUI (cargo run -p rpa-gui)
cargo run -p rpa-egui  # GUI egui
cargo test -p rpa-gui --test gui_tui                  # tous les tests TUI
cargo test -p rpa-gui --test budget_gui grille_2026   # un seul test
cargo run -q -p rpa-core --bin rpa -- check examples/ledger/main.beancount   # repli si rledger absent
just archiver <id>  # archive un change : refuse tant qu'une tâche de tasks.md n'est pas cochée
```

- **Clippy et tests verts avec `-D warnings`** ; `unsafe_code = "forbid"` (lints
  workspace).
- **`just setup`** après un clone (active les hooks `githooks/`).
- Le **commit** revalide le ledger via le hook `pre-commit` (ou l'écran Git), ainsi que la
  traçabilité spec → test quand l'index touche `crates/`, `openspec/` ou `scripts/`.
  Le message type est `ledger: AAAA-MM — saisie/édition (N fichiers)`.

## Structure du dépôt

```
/examples/ledger            # ledger d'EXEMPLE (données fictives) : recette, golden de tests
  main.beancount            # options + includes (globs par année/budget)
  accounts.beancount        # open/close + plan de comptes (français, sans accents)
  commodities.beancount
  budgets/AAAA.beancount    # budgets : custom "budget" (convention Fava)
  allocations_epargnes.beancount  # enveloppes d'épargne : custom "allocation"
  transactions/AAAA/MM.beancount  # un fichier par mois
/crates
  rpa-core                  # wrapper rustledger : load, snapshot, resolution, writers + binaire rpa
  rpa-budget                # budget pur : grille postes×12 mois, rollover, duplication d'année
  rpa-git                   # git2 : statut, commit (avec revalidation), historique
  rpa-gui                   # ratatui/crossterm (binaire rpa-tui) : état, worker, vues
/docs                       # ADR (décisions d'architecture) et notes techniques
/openspec                   # specs par parcours utilisateur, changes, traçabilité
```

L'architecture (worker, vues, writers, pièges ratatui), les conventions non
négociables et le workflow de change sont décrits dans `AGENTS.md`.

## Éditeur de ledger

Toutes les écritures passent par les **writers** de `rpa-core`
(copie scratch + pré-validation + écriture atomique tmp+rename + blocs
canoniques déterministes). N'écrivez pas votre propre chemin d'écriture.

## Reporting

- **Ledger** : signalez chaque modification (`just check-ledger`).
- **Vulnérabilités / dépendances** : un ticket, avec l'identifiant de l'étude
  (advisory, licence, bans). Vérifiez le `CI` (jobs `cargo-audit`,
  `cargo-deny`).
- **Sensibilité** : les montants, IBAN, noms tiers, SIREN/SIRET, sorties bancaire
  export sont **données de sécurité** — ne les partagez pas dans les tickets.

## Licence

**GPL-3.0-only** (dérivé de rustledger, GPL‑3.0, ADR-001). Ne remplacez pas
la licence. Les dépendances de développement sont listées dans
`THIRD_PARTY_LICENSES.md`.