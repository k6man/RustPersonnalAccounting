# Proposition — trancher le scénario « Directive synthétisée »

## Why

`ouvrir-ledger/Directives sourcées/Directive synthétisée` promet une localisation en erreur pour une
directive sans source, « ex. transaction de pad ». Or aucune directive sans source n'existe dans le
`Snapshot` : `directives()` renvoie les entrées du parseur, chacune portant déjà `file_id` et `span`.
Le moteur `rustledger` synthétise ses pad transactions en interne, sans les exposer comme directives,
et l'application n'a aucun usage d'une directive qu'elle ne pourrait pas éditer (l'écriture
chirurgicale suppose un fichier et une ligne réels). Le scénario décrit donc un cas qui ne peut pas
se produire ; le test qui le prétendait couvrait en réalité un index hors bornes, et il a été
démarqué (commit `8895940`). Le laisser ainsi laisse une dette de traçabilité que rien ne peut
éteindre.

## What Changes

- **Décision : retirer le scénario plutôt que fabriquer des directives sans source.** Faire produire
  au code une directive synthétique n'aurait aucun appelant : `source_of`, `span_of` et les writers
  n'ont de sens que sur une directive éditable, et exposer un pad calculé par le moteur
  complexifierait le `Snapshot` pour satisfaire une phrase de spec.
- Le scénario est remplacé par un scénario qui décrit le contrat réel du code : localiser un index
  qui ne correspond plus à une directive du `Snapshot` (index périmé après rechargement, hors bornes)
  retourne `CoreError::NoSource` avec cet index, et rien n'est écrit.
- OpenSpec interdit de retirer un scénario d'un requirement `MODIFIED` : le delta remplace donc le
  requirement `Directives sourcées` par `Localisation des directives` (`REMOVED` + `ADDED`), même
  promesse d'édition chirurgicale, avec la précision que toute directive du `Snapshot` vient du
  parseur et porte sa source.
- Le commentaire de `CoreError::NoSource` ne cite plus la « directive synthétisée, ex. transaction de
  pad » : il décrit l'index sans directive.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `ouvrir-ledger` : `Directives sourcées` est remplacé par `Localisation des directives` ; le
  scénario `Directive synthétisée` disparaît, `Index périmé après rechargement` le remplace et le
  requirement précise l'origine parser-only des directives.

## Impact

- `openspec/specs/ouvrir-ledger/spec.md` (fusion à l'archive).
- `crates/rpa-core/src/error.rs` (commentaire de `NoSource`), `crates/rpa-core/tests/ouvrir_ledger.rs`
  (test de l'erreur et de l'absence d'écriture), `crates/rpa-core/src/snapshot.rs` si un commentaire y
  mentionne encore une source absente.
- `openspec/GAPS.md` : l'écart passe en historique, référence à ce change.
- `openspec/specs-tests-non-couverts.txt` : l'entrée `Directive synthétisée` est retirée à la
  régénération (dette 38 → 37). Le commit de proposition y ajoute temporairement la nouvelle clé
  `Index périmé après rechargement`, faute de test avant l'implémentation ; elle disparaît avec le
  marqueur.
- Aucun changement de comportement : le code implémente déjà l'erreur, seule la spec cesse de promettre
  un cas impossible.
