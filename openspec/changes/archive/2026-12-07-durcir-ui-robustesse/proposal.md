# Durcir l'interface et les états d'erreur

## Why

Quatre défauts de robustesse de la revue 0.2.2 (M10, M11, M14, M17) laissent l'application dans un
état faux après une action pourtant réussie, ou lui font perdre ses réglages :

- après un import réussi, l'onglet Import reste en chargement ; Échap y annonce « import annulé »
  alors que l'écriture a eu lieu (M10) ;
- un TOML de préférences illisible est remplacé par les défauts à la première sauvegarde : chemin du
  ledger, profil d'import et rollover disparaissent (M11) ;
- une panic ou un échec de démarrage après `enable_raw_mode` laisse le terminal en raw et en écran
  alterné (M14) ;
- le budget panique sur une année hors bornes (`expect`), `month_start_exclusive(0)` renvoie janvier
  au lieu de `None`, et ↓ ne fait pas défiler la grille au-delà de la fenêtre (M17).

## What Changes

- Import : `reset_apres_ecriture` remet `en_chargement = false` ; scénario « Écriture réussie »
  ajouté à « État de l'écran Import » (le comportement était déjà promis, pas tenu).
- Préférences : un fichier illisible n'est jamais réécrit avant d'être corrigé ou supprimé ; le
  diagnostic reste consultable ; scénario « TOML corrompu non écrasé ».
- Terminal : garde `Drop` + hook de panic restaurant mode cooked, écran principal, curseur et
  souris ; nouveau requirement « Restauration du terminal ».
- Budget : plus d'`expect` dans `BudgetGrid::build`, `month_start_exclusive(0)` vaut `None`, ↓
  avance le défilement d'une ligne ; scénario « Année hors bornes ».
- Tests de non-régression.

## Impact

- Specs : `importer-releve`, `regler-application`, `naviguer-application`, `piloter-budget`.
- Code : `crates/rpa-gui/src/views/import.rs`, `config.rs`, `main.rs`, `app.rs` (flash du
  diagnostic), `crates/rpa-budget/src/grid.rs`, `views/budget.rs`.
- Pas d'API publique, pas de dépendance, pas de migration de données.
