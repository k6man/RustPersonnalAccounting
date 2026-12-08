# Tasks — geler la dette de traçabilité

## 1. Script

- [ ] 1.1 `lire_dette()` : toute ligne non-commentaire est refusée ; erreur dédiée listant les entrées et rappelant de poser le marqueur `// spec:` au lieu de compléter la liste.
- [ ] 1.2 Supprimer les branches « dette obsolète » et « dette fantôme » (subsumées).
- [ ] 1.3 Retirer `ecrire_dette()`, `ENTETE_DETTE` et le mode `--ecrire-dette` ; argument inconnu → message d'usage et code 2.
- [ ] 1.4 Réécrire l'en-tête du fichier de dette (gel daté, règle, marche à suivre).
- [ ] 1.5 Adapter le compteur : `scénarios · couverts · sans marqueur`, sans parenthèse de dette.

## 2. Recette et documentation

- [ ] 2.1 Retirer la recette `verifier-specs-dette` du `justfile`.
- [ ] 2.2 `AGENTS.md` : remplacer « la liste ne peut que rétrécir » et la référence à `verifier-specs-dette` par la règle du gel.
- [ ] 2.3 `openspec/GAPS.md` : préciser que toute entrée est refusée par `just check`.

## 3. Preuves par scénario

- [ ] 3.1 Fichier à son en-tête : `python3 scripts/verifier_specs.py` vert, compteur 250 · 250 · 0.
- [ ] 3.2 Ajouter une entrée (scénario couvert) → échec nommant l'entrée ; restaurer, `cmp` identique.
- [ ] 3.3 Retirer un marqueur de test → échec « sans marqueur » ; restaurer, `cmp` identique.
- [ ] 3.4 Entrée ajoutée **et** marqueur retiré → échec : c'est le trou d'aujourd'hui (l'entrée
  taisait le scénario manquant) ; vérifier les deux messages et restaurer le marqueur.
- [ ] 3.5 `--ecrire-dette` → code 2, fichier de dette inchangé (`cmp`).

## 4. Vérification finale

- [ ] 4.1 `just check` vert.
- [ ] 4.2 `openspec validate --all --strict` vert.

## Workflow follow-up

- Archiver avec `openspec archive geler-la-dette-de-tracabilite` dans le dernier commit, puis
  relancer `openspec validate --all --strict`.
