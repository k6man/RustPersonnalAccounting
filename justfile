# RustPersonalAccounting — pour usage/recette
set positional-arguments

_default:
    @just --list

# Initialisation du dépôt (hooks git) — à faire après un clone.
setup:
    git config core.hooksPath githooks
    chmod +x githooks/pre-commit
    @echo "hooksPath = githooks ✓  (rledger : brew install rustledger)"

# Attache le hook pre-commit de CE dépôt à un dépôt de ledger externe
# (le vrai ledger du foyer, cf. docs/ADR-004) — une seule fois après
# création de ce dépôt. Usage : just setup-ledger /chemin/vers/ledger
setup-ledger dossier:
    #!/usr/bin/env bash
    set -euo pipefail
    git -C "{{dossier}}" rev-parse --show-toplevel >/dev/null 2>&1 \
        || { echo "« {{dossier}} » n'est pas un dépôt git ($(cd '{{dossier}}' 2>/dev/null || echo '?'))" >&2; exit 1; }
    [ -f "{{dossier}}/main.beancount" ] \
        || { echo "ERREUR : pas de main.beancount à la racine de « {{dossier}} » (convention ADR-004)" >&2; exit 1; }
    git -C "{{dossier}}" config core.hooksPath "$PWD/githooks"
    echo "hooks du ledger externe → $PWD/githooks ✓"

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

# Validation du ledger d'exemple (données fictives, recette) via le binaire
# rustledger (installé par brew).
check-ledger:
    @if command -v rledger >/dev/null; then rledger check examples/ledger/main.beancount; \
    else \
      echo "rledger absent — repli rpa (binaire du crate rpa-core)"; \
      cargo run -q -p rpa-core --bin rpa -- check examples/ledger/main.beancount; \
    fi

# Avec `--strict`, comme la CI : `just check` et GitHub rendent le même verdict.
openspec-validate:
    openspec validate --all --strict

# Archive un change : refuse tant qu'une tâche de `tasks.md` n'est pas cochée,
# puis `openspec archive <id>` et `openspec validate --all --strict`.
# Usage : just archiver <id>
archiver id:
    #!/usr/bin/env bash
    set -euo pipefail
    command -v openspec >/dev/null \
        || { echo "ERREUR : « openspec » introuvable dans le PATH" >&2; exit 1; }
    change="openspec/changes/{{id}}"
    [ -d "$change" ] \
        || { echo "ERREUR : change inconnu ou déjà archivé : {{id}} (voir « openspec list »)" >&2; exit 1; }
    [ -f "$change/tasks.md" ] \
        || { echo "ERREUR : {{id}} n'a pas de tasks.md" >&2; exit 1; }
    restantes=$(grep -n '^[[:space:]]*[-*] \[ \]' "$change/tasks.md" || true)
    if [ -n "$restantes" ]; then
        echo "ERREUR : tâches non cochées dans $change/tasks.md :" >&2
        echo "$restantes" >&2
        echo "Cocher ces cases (ou les retirer) avant d'archiver." >&2
        exit 1
    fi
    openspec archive {{id}} --yes
    openspec validate --all --strict

# Traçabilité spec → test : chaque scénario doit avoir un marqueur
# « // spec: … » attaché à un `#[test]` ; la liste de dette est close
# (aucune entrée acceptée, aucun test `#[ignore]` compté).
verifier-specs:
    python3 scripts/verifier_specs.py

# Tests du script de traçabilité (stdlib seule : unittest).
test-scripts:
    python3 -m unittest discover -s scripts -p "test_*.py" -q

# Validation statique des workflows GitHub : syntaxe, expressions `${{ … }}`,
# contextes (actionlint). Un parseur YAML ne voit ni une propriété inexistante
# comme `github.ref_typ` ni un `concurrency` mal placé.
# Installer : brew install actionlint.
workflows:
    #!/usr/bin/env bash
    set -euo pipefail
    command -v actionlint >/dev/null \
        || { echo "ERREUR : « actionlint » introuvable (brew install actionlint)" >&2; exit 1; }
    actionlint

# Couverture de code via cargo-llvm-cov. Nécessite le composant
# `llvm-tools-preview` (rustup component add llvm-tools-preview) et
# cargo-llvm-cov (cargo binstall cargo-llvm-cov). Génère un rapport LCOV dans
# target/llvm-cov/lcov.info et échoue si la couverture des lignes passe sous
# 80 % (même seuil que la CI). Hors `just check` : plus lent
# (instrumentation LLVM) et outil non installé par défaut — la CI a son job
# dédié.
coverage:
    cargo llvm-cov --workspace --all-features --lcov --output-path target/llvm-cov/lcov.info --fail-under-lines 80

check: fmt-check clippy test check-ledger openspec-validate verifier-specs test-scripts workflows

build:
    cargo build --workspace

run:
    cargo run -p rpa-gui
