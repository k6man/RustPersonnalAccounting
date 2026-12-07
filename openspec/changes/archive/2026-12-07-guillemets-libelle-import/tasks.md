# Tasks — guillemets du libellé à l'import

## 1. Spec

- [x] 1.1 Delta `importer-releve` : `MODIFIED` de `Import de relevé`, phrase finale distinguant les guillemets délimitants d'un guillemet du relevé.
- [x] 1.2 Recopier les quatre scénarios existants (`Relevé valide`, `Correction du compte de contrepartie`, `Posting élidé de la contrepartie`, `Tiers et libellé séparés`) et ajouter le scénario `Guillemet dans le nom du marchand`.
- [x] 1.3 Resserrer la phrase du requirement sous la limite de 500 caractères de `openspec validate --strict` (470) sans perdre de comportement : « corrigé (libellé et contrepartie) », la provenance « extrait du relevé » restant portée par le contexte et les scénarios.

## 2. Tests

- [x] 2.1 Scinder `entete_guillemets_echappes_et_chaine_non_refermee` en `guillemet_du_marchand_conserve_dans_tiers_et_libelle` (guillemets échappés, marqueur `// spec: importer-releve/Import de relevé/Guillemet dans le nom du marchand`) et `entete_chaine_non_refermee_garde_le_libelle` (garde-fou hors spec, commentaire expliquant l'entrée inatteignable).
- [x] 2.2 Aucun marqueur `// spec:` sur la chaîne non refermée : la dette de traçabilité ne bouge pas (68).

## 3. Vérification

- [x] 3.1 `cargo test -p rpa-gui --test import_gui` vert (12 tests).
- [x] 3.2 `just check` vert, dont `verifier-specs` (245 scénarios · 177 couverts · 68 sans marqueur).
- [x] 3.3 `openspec validate --all --strict` sans erreur (13/13).

## Workflow follow-up

- Relire le change, puis archiver dans son dernier commit (`openspec archive guillemets-libelle-import`) et revalider.
- Aucun écart de `openspec/GAPS.md` à fermer : le change ne corrige pas un comportement, il l'écrit.
