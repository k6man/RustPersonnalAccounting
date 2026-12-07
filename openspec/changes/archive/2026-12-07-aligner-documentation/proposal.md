# Aligner la documentation sur le comportement réel

## Why

La revue complète de la 0.2.2 a relevé des écarts entre specs, README et code, sans bug
fonctionnel associé :

- `openspec/GAPS.md` est daté du 2026-12-04 et annonce « 130 scénarios, 32 clés marquées,
  98 sans marqueur » ; la mesure réelle après les lots 1 et 2 est **225 scénarios, 142 couverts,
  83 en dette**.
- `naviguer-application` décrit **sept** écrans et Ctrl+1..7/F1..F7 alors que l'application en a
  **neuf** (Import, Épargne / Allocations) et que le routage va jusqu'à 9, tests à l'appui. La
  barre d'aide permanente répète l'erreur à l'écran.
- `ouvrir-ledger` promet un échec fatal `CoreError` sur include manquant : le loader renvoie en
  fait un ledger chargé mais invalide (`E0001`) et `rpa check` sort en 1. La spec promet aussi une
  span d'octets que `SourceRef` n'expose pas (fichier + ligne seulement).
- `regler-application` ignore `profil_import_defaut`, pourtant persisté et documenté dans le
  README.
- `piloter-budget` annonce une note d'avertissement sur les intérêts du budget d'épargne qui
  n'existe nulle part dans l'UI.
- Le README décrit un « double-clic pour modifier » et un « bouton pour supprimer » qui ne
  correspondent plus au journal (un clic sélectionne, les boutons Modifier/Supprimer sont dans la
  barre d'action).
- `main.rs` documente `COMPTA_ECRAN` jusqu'à `git`, alors que `import`, `allocations`/`epargne` et
  `aucun` sont acceptés.

Ces écarts nusent à la confiance dans les specs : une exigence fausse ne peut pas servir de
critère d'acceptation.

## What Changes

- Réécrire le paragraphe « Ouverts » de `openspec/GAPS.md` avec les chiffres mesurés et y ajouter
  les écarts corrigés par ce change.
- Spec `naviguer-application` : neuf écrans, Ctrl+1..9 / F1..F9, barre d'aide alignée.
- Spec `ouvrir-ledger` : comportement réel de l'include manquant (ledger invalide, pas d'échec
  fatal) et suppression de la promesse de span d'octets.
- Spec `regler-application` : `profil_import_defaut` fait partie du contenu persisté.
- Spec `piloter-budget` : suppression de la note « intérêts » inexistante, le budget d'épargne
  reste spécifié.
- README : ligne Journal (clic = sélection, boutons Modifier/Supprimer) et barre d'aide à neuf
  onglets.
- `main.rs` : liste `COMPTA_ECRAN` complète.

Aucun changement de comportement, sauf le texte de la barre d'aide (copie UI).

## Impact

- Specs : `naviguer-application`, `ouvrir-ledger`, `regler-application`, `piloter-budget`.
- Code : `crates/rpa-gui/src/app.rs` (une chaîne d'aide + commentaires de test),
  `crates/rpa-gui/src/main.rs` (doc de module).
- Documentation : `README.md`, `openspec/GAPS.md`.
- Pas d'API, pas de dépendance, pas de migration.
