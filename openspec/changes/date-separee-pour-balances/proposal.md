# Proposal

## Why

`household-cli balances` accepte aujourd'hui **deux** orthographes pour la même option :
`--date=2026-01-01` (la seule spécifiée) et rien d'autre — la forme séparée `--date 2026-01-01`,
pourtant la convention GNU la plus répandue (et la seule que produisent naturellement les scripts
qui passent une variable : `--date "$jour"`), échoue en code d'usage 2.

Cet état vient de l'histoire du binaire, pas d'un choix : `balances` traitait son premier argument
comme le chemin du ledger, si bien que `--date=…` a d'abord été accepté parce qu'un seul jeton
portait à la fois l'option et sa valeur (`openspec/changes/archive/2026-12-05-corriger-verification-cli`).
Depuis, l'analyse est indépendante de l'ordre, mais la syntaxe est restée collée.

Deux orthographes pour une option, c'est deux chemins de code, deux messages d'erreur et une
ambiguïté de spécification pour aucun bénéfice : une seule doit rester, et ce doit être celle que
les utilisateurs tapent spontanément.

## What Changes

- **Nouvelle forme unique** : `household-cli balances [<main.beancount>] [--date AAAA-MM-JJ]` — la
  valeur de `--date` est **l'argument suivant**, date et chemin restant acceptés dans n'importe quel
  ordre.
- **Forme collée retirée** : `--date=2026-01-01` n'est plus une option valide ; elle sort en code
  d'usage 2 avec un message qui donne la forme attendue (`--date AAAA-MM-JJ`), au lieu du message
  actuel qui conseille la forme `=` (inversé).
- **Valeur manquante** : `--date` en dernier argument donne un message explicite et le code 2.
- `USAGE`, le commentaire de module du binaire et les quatre tests CLI qui utilisent `--date=…` sont
  alignés ; un test par nouveau scénario.

## Décisions

- **Le jeton suivant est toujours consommé comme valeur**, même s'il commence par `-` (`--date
  -1` → « date invalide : -1 »). Aucun chemin ne peut être avalé par erreur : `--date` sans date
  valide est une erreur, pas un repli silencieux.
- **Pas de forme courte `-d`** ni d'autre option : une seule syntaxe, documentée une fois.
- Le message d'erreur de la forme collée nomme la forme attendue plutôt que « option inconnue » :
  l'utilisateur qui a l'habitude du `=` est débloqué sans lire la doc.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `valider-et-versionner` : « Commande balances » — la syntaxe de l'option devient `--date
  AAAA-MM-JJ` (valeur séparée), la forme `--date=…` est refusée, et un scénario couvre la valeur
  manquante.

## Impact

- **Crates touchées** : `household-core` seulement (`src/bin/household-cli.rs` et
  `tests/cli.rs`). La bibliothèque, la TUI, le writer et le format du ledger ne changent pas.
- **Format ledger / fichiers de préférences** : aucun changement.
- **Compatibilité** : rupture d'interface pour les scripts qui passent `--date=…` (aucun appelant
  interne : le binaire n'est utilisé que par le hook `pre-commit`, qui appelle `check`). Le
  remplacement est mécanique (`--date=2026-01-01` → `--date 2026-01-01`). Le binaire n'étant pas
  publié (tag `v0.1.0`, pas de push), le coût est nul hors scripts locaux.
