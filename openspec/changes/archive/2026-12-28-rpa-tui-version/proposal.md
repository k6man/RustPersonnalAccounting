# Change : rpa-tui-version

## Pourquoi

Le binaire `rpa` expose `--version` (depuis v0.2.1) qui affiche `rpa <version>` via
`env!("CARGO_PKG_VERSION")`, mais le binaire `rpa-tui` ne l'expose pas. Les utilisateurs
qui installent les binaires de release ne peuvent pas vérifier la version de `rpa-tui`
sans le lancer en TUI.

## Quoi

Ajouter `--version` au binaire `rpa-tui` avec le même contrat que `rpa` :

- `rpa-tui --version` affiche `rpa-tui <version>` sur la sortie standard et sort en 0,
  sans initialiser le terminal ni résoudre de ledger.
- La version est lue via `env!("CARGO_PKG_VERSION")` (jamais en dur).
- `--version` est reconnu comme premier argument, avant toute initialisation.
- Tout argument supplémentaire est un usage invalide (code 2).

Le requirement « Version du binaire » de la capability `valider-et-versionner` est
étendu pour couvrir les deux binaires.

## Impact

- **Code** : `crates/rpa-gui/src/main.rs` — parsing de `--version` en tête de `run()`.
- **Specs** : delta `valider-et-versionner` — requirement « Version du binaire » modifié
  pour couvrir `rpa` et `rpa-tui`.
- **Tests** : tests de non-régression pour les scénarios `rpa-tui --version`.
