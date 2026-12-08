# Proposition — geler la dette de traçabilité

## Why

La dette est à zéro : 250 scénarios, 250 marqueurs. Mais `verifier-specs` accepte encore la porte
de sortie qui l'a créée — inscrire un scénario dans `openspec/specs-tests-non-couverts.txt` suffit à
faire passer `just check`. La liste a été vidée par dix lots ; sans changement, la prochaine dérive
revient par le même chemin, en silence, et l'outil de régénération (`--ecrire-dette`) est même là
pour l'écrire à la place du développeur. Le fichier a rempli son rôle : il ne lui reste qu'à
constater que la règle tient. On le fige à son en-tête et le contrôle échoue dès qu'une entrée
réapparaît.

## What Changes

- `scripts/verifier_specs.py` : toute ligne non-commentaire du fichier de dette est une erreur,
  qu'elle corresponde ou non à un scénario non marqué. Le message dit quoi faire : poser le marqueur
  `// spec: <capability>/<Requirement>/<Scenario>` au-dessus du test, jamais ajouter la clé.
  - Les branches « dette obsolète » et « dette fantôme » disparaissent : subsumées par « aucune
    entrée n'est admise ».
  - Le mode `--ecrire-dette` est retiré ; un argument inconnu produit une erreur d'usage (code 2),
    pour qu'une habitude ancienne échoue bruyamment au lieu de faire un simple contrôle.
  - Le compteur perd la mention `(dette : N)` : la dette n'est plus un compte, c'est un interdit.
- `justfile` : la recette `verifier-specs-dette` disparaît (plus d'outil qui écrit l'état interdit).
- `openspec/specs-tests-non-couverts.txt` : en-tête réécrit — fichier conservé comme mémoire de la
  règle, aucune entrée acceptée, date du gel.
- `AGENTS.md` : la règle « la liste ne peut que rétrécir » devient « la liste est close : un
  scénario sans marqueur est une régression » et la référence à `verifier-specs-dette` tombe.
- `openspec/GAPS.md` : le paragraphe « Ouverts » dit que l'entrée est refusée par `just check`, pas
  seulement « à traiter ».

## Capabilities

### New Capabilities

Aucune : rien ne change pour l'utilisateur du logiciel, seulement la porte de validation du dépôt.

### Modified Capabilities

Aucune. D'où `skip_specs: true`.

## Impact

- `scripts/verifier_specs.py`, `justfile`, `openspec/specs-tests-non-couverts.txt` (en-tête),
  `AGENTS.md` (« Cohérence specs ↔ code ↔ tests »), `openspec/GAPS.md`.
- Aucun code Rust, aucune spec, aucun test Rust touchés. `just check` garde sa liste de recettes ;
  seule la recette de régénération de dette disparaît.

## Vérifications prévues

Aucun harnais Python n'existe dans le dépôt (un seul script, pas de suite) : la preuve se fait par
scénarios, avec sauvegarde et `cmp` à la restauration.

- Fichier à son en-tête → vert (compteur 250 · 250 · 0).
- Une ligne ajoutée à la main, scénario pourtant couvert → échec qui nomme l'entrée.
- Un marqueur retiré, sans toucher à la liste → échec « scénario sans marqueur » (comportement
  actuel conservé).
- Les deux à la fois → les deux messages, un seul code de sortie non nul.
- `--ecrire-dette` → erreur d'usage, aucun fichier réécrit.
