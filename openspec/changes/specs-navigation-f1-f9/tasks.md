# Tasks

## 1. Vérification du change (phase apply)

- [ ] 1.1 Revalider la forme du change et des specs après toute retouche :
  `openspec validate --all --strict` doit passer sans erreur (14 items attendus).
- [ ] 1.2 Vérifier la traçabilité spec → test après fusion des deltas :
  `just verifier-specs` doit passer — les noms de scenarios étant inchangés,
  les 278 marqueurs `// spec:` existants restent valides (0 scenario sans
  marqueur, 0 marqueur orphelin).

## Workflow follow-up

- Soumettre le change à **relecture humaine** avant tout apply (AGENTS.md :
  ne pas coder tant que le change n'est pas approuvé).
- Après approbation, archiver avec `just archiver specs-navigation-f1-f9`
  (fusionne les deltas dans `openspec/specs/`, refuse tant qu'une tâche de
  `tasks.md` n'est pas cochée).
- Après archive, vérifier : `grep -rn "Ctrl+1" openspec/specs/` ne retourne
  rien et `just check` reste vert.
