# Tasks

## 1. Explorateur intégré (household-gui)

- [ ] 1.1 Ajouter `ratatui-explorer` épinglé `=0.1.1` (compatible ratatui 0.26 / crossterm 0.27)
      — vérifier : `cargo metadata` résout une seule version de ratatui
- [ ] 1.2 `views::import` : état `explorateur`, actions `OuvrirExplorateur` /
      `ImporterFichier`, ouverture sur le dossier du dernier fichier (à défaut `HOME`), rendu
      en superposition centrée avec titre du dossier courant — vérifier :
      `cargo test -p household-gui --test gui_tui import_explorateur` passe
- [ ] 1.3 Touches : navigation déléguée au crate, Entrée choisit un fichier ou descend dans un
      dossier, Échap referme sans choisir ; la saisie manuelle du chemin importe directement —
      vérifier : tests d'état de l'écran Import verts
- [ ] 1.4 `app` : l'action `OuvrirExplorateur` ouvre l'explorateur, `ImporterFichier` envoie
      `Command::Importer` avec le fichier retenu (plus de `rfd` dans l'import) — vérifier :
      `cargo build -p household-gui` passe
- [ ] 1.5 Tests des trois scénarios (sélection, Entrée sur un dossier, Échap) sur un dossier
      scratch réel, plus rendu de l'explorateur — vérifier : `cargo test -p household-gui`

## 2. Vérification et documentation

- [ ] 2.1 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace,
      `rledger check`, `openspec validate`, `verifier-specs`) — vérifier : vert
- [ ] 2.2 `AGENTS.md` : noter l'explorateur de l'écran Import et l'épinglage de
      `ratatui-explorer` — vérifier : section ratatui à jour

## Workflow follow-up

- Passer l'archive (`openspec archive explorateur-fichier-import`) dans le dernier commit du change.
