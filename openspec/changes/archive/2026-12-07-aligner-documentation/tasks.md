# Tasks

## 1. Specs alignées sur le code

- [x] 1.1 `naviguer-application` : neuf écrans, Ctrl+1..9 / F1..F9, scénario du dernier écran et
      exigence « Barre d'aide permanente » — vérifier : `openspec validate --all --strict`
- [x] 1.2 `ouvrir-ledger` : include manquant décrit comme ledger invalide (`E0001`, `rpa check`
      sort en 1), span d'octets retirée de « Directives sourcées » — vérifier :
      `cargo test -p rpa-core --test cli check_include_manquant_sort_en_un`
- [x] 1.3 `regler-application` : `profil_import_defaut` dans le contenu persisté, scénario du
      profil relu — vérifier : `just check`
- [x] 1.4 `piloter-budget` : note « intérêts » retirée, budget d'épargne conservé — vérifier :
      `just verifier-specs`

## 2. Code et commentaires

- [x] 2.1 Barre d'aide de `app.rs` : `Ctrl+1..9` / `F1..F9` ; commentaire de test `F1..F7` corrigé
      — vérifier : test de buffer de la barre d'aide
- [x] 2.2 `main.rs` : liste `COMPTA_ECRAN` complète (`import`, `allocations`/`epargne`, `aucun`) —
      vérifier : `cargo doc -p rpa-gui --no-deps` sans avertissement de lien

## 3. Documentation utilisateur

- [x] 3.1 README, écran Journal : clic = sélection, boutons `[ Modifier ]` / `[ Supprimer ]`,
      suppression confirmée — vérifier : relecture, plus de « double-clic »
- [x] 3.2 `openspec/GAPS.md` : chiffres mesurés (228 scénarios, 145 couverts, 83 en dette) et
      historique du lot 2 — vérifier : `just verifier-specs`

## 4. Vérification

- [x] 4.1 `just check` complet vert, puis archive du change (`openspec archive
      aligner-documentation`) dans le dernier commit — vérifier : sortie du script de traçabilité
