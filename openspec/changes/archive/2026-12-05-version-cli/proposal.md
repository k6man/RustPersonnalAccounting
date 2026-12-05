# Proposal

## Why

Le dépôt publie depuis ce soir des binaires précompilés (`release.yml`) en plus du tag : qui
télécharge une archive, ou qui ouvre un rapport de bogue, doit pouvoir dire **quelle version** il
exécute. Aujourd'hui `rpa` n'a aucun moyen de le faire : `rpa --version` tombe dans la branche
« commande inconnue » et sort en erreur d'usage 2. Les seules traces de la version sont
`Cargo.toml`, le CHANGELOG et le tag git — aucun n'est disponible depuis une archive téléchargée
sans son dépôt.

C'est aussi une lacune interne : `just check` et la CI valident un binaire, mais rien ne garantit que
le binaire construit correspond bien à la version annoncée.

## What Changes

- **`rpa --version`** : affiche `<nom> <version>` (`rpa 0.2.0`) sur la sortie standard et sort en 0,
  sans charger ni résoudre aucun ledger (la version ne dépend pas des données).
- **Aucun argument admis** : `rpa --version <autre chose>` est un usage invalide (code 2) avec
  l'usage affiché — l'option ne se mélange pas aux sous-commandes.
- `USAGE`, le commentaire de module du binaire et la doc de `run` mentionnent la nouvelle option ;
  trois tests CLI, un par scénario.

## Décisions

- **Pas de forme courte `-V`** : le dépôt a explicitement refusé la double syntaxe pour `--date`
  (change `date-separee-pour-balances`) ; une option, une orthographe, documentée une fois.
- **`--version` avant la répartition des sous-commandes** : l'option est reconnue comme premier
  argument, avant `check`/`balances`, pour ne pas devenir « commande inconnue ».
- **Pas de sous-commande `rpa version`** : un seul chemin, et `--version` est ce que les scripts et
  les paquets attendent.
- **Version lue à la compilation** (`env!("CARGO_PKG_VERSION")`) : `Cargo.toml` reste l'unique
  source de vérité, aucune constante à tenir à jour à la main.
- **Hors périmètre** : `--version` sur `rpa-tui` (la TUI n'est pas un outil de script ; à ouvrir dans
  un change séparé si le besoin apparaît), et le détail des dépendances (`--version` long à la
  `cargo`).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `valider-et-versionner` : nouveau requirement « Version du binaire » — `rpa --version` affiche la
  version du workspace sans résoudre de ledger, et refuse tout argument supplémentaire.

## Impact

- **Crates touchées** : `rpa-core` seulement (`src/bin/rpa.rs`, `tests/cli.rs`).
- **Format ledger / préférences / writer** : aucun changement.
- **Compatibilité** : purement additif — aucune commande existante ne change de comportement ;
  `--version` était jusqu'ici une commande inconnue (code 2).
