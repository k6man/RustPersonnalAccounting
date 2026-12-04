# Tasks

## 1. Vue Import (household-gui)

- [ ] 1.1 `ChampCorrige` (`Libelle`, `CompteContrepartie`) dans `Correction` ; `e` ouvre le
      libellé, `c` le compte de contrepartie prérempli — vérifier : `cargo test -p household-gui
      --test gui_tui import_correction` passe
- [ ] 1.2 `valider_correction` : écrire le libellé ou le compte du posting de contrepartie du
      brouillon (compte vide = inchangé) — vérifier : `brouillons_inclus` expose le compte corrigé
- [ ] 1.3 Colonne « Contrepartie » dans la table (le compte de contrepartie, pas le compte du
      profil) — vérifier : test de rendu
- [ ] 1.4 Barre d'aide : `c` / Compte, et invite de correction « Compte de contrepartie » —
      vérifier : test de rendu
- [ ] 1.5 Tests : correction du compte prise en compte à l'écriture, ligne non corrigée
      inchangée, Échap annule — vérifier : tests verts

## 2. Vérification et documentation

- [ ] 2.1 `just check` complet — vérifier : vert
- [ ] 2.2 `openspec/GAPS.md` : historiser l'écart (brouillon corrigeable seulement au libellé) —
      vérifier : entrée datée

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-compte-import`) dans le dernier commit du change.
