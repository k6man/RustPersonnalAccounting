# Tasks

## 1. Vue Import (household-gui)

- [x] 1.1 `ChampCorrige` (`Libelle`, `CompteContrepartie`) dans `Correction` ; `e` ouvre le
      libellé, `c` le compte de contrepartie prérempli — vérifier :
      `cargo test -p household-gui --test gui_tui import_correction_du_compte_de_contrepartie`
      passe
- [x] 1.2 `valider_correction` : écrire le libellé ou le compte du posting de contrepartie du
      brouillon (saisie vide = inchangée) — vérifier : `brouillons_inclus` expose le compte
      corrigé (même test)
- [x] 1.3 Colonne « Contrepartie » (compte de contrepartie, pas le compte du profil), largeur
      suffisante pour un compte complet — vérifier : test de rendu
- [x] 1.4 Barre d'aide : `c` / Compte, et invite « Compte de contrepartie » — vérifier : test de
      rendu `import_render_inclusion_et_correction`
- [x] 1.5 Tests : compte corrigé pris en compte à l'écriture, ligne non corrigée intacte, Échap
      annule — vérifier : 8 tests `import_*` verts

## 2. Vérification et documentation

- [x] 2.1 `just check` complet — vérifier : vert
- [x] 2.2 `openspec/GAPS.md` : écart historisé (brouillon corrigeable au libellé seulement) —
      vérifier : entrée datée

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-compte-import`) dans le dernier commit du change.
