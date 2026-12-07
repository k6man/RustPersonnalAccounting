# Proposition — arbitrer les devises : euro uniquement

## Why

L'interface accepte aujourd'hui `10 USD` (`Montants et devises`), mais rien en aval ne suit : les
soldes, le budget et les rapports ne comptent que `EUR` (`viewmodel.rs:384-395`), et une transaction
en dollars disparaît des totaux sans que l'écran le signale. Un chiffre faux qui a l'air juste est
pire qu'un refus.

La décision retenue est **l'euro uniquement, sans exception** : le foyer tient une seule devise, et
l'outil doit le dire au lieu de laisser croire qu'il gère le reste. Une conversion ou un taux serait
un chantier d'une autre nature (taux historiques, arrondis, valorisation d'un patrimoine
multi-devises) que rien ne réclame aujourd'hui.

Conséquence assumée : une transaction déjà libellée en devise étrangère (importée, ou écrite à la
main avant cette décision) reste dans le ledger et dans le journal, mais son édition est **refusée**
avec un motif qui nomme la devise. L'alternative — conserver la devise d'une ligne inchangée pour
laisser l'édition possible — a été écartée : elle demande une exception dans la validation, rend le
comportement dépendant de l'historique du texte tapé, et laisse subsister une devise que ni les
soldes ni les rapports ne comptent.

## What Changes

- `Brouillon::erreurs` refuse toute devise autre que `EUR` avec un motif qui la nomme
  (« devise non gérée : USD ») ; `parse_montant` reste un découpage tolérant, le refus est une règle
  de brouillon, pas de syntaxe. Ouvrir une transaction étrangère depuis le journal produit donc un
  brouillon refusé, sans écriture.
- Delta `saisir-transaction` : `MODIFIED` de `Montants et devises` (euro obligatoire) **et** de
  `Fidélité de l'édition`, dont le scénario « Édition d'une transaction en devise » est remplacé par
  « Transaction étrangère refusée à l'édition » — sans quoi la spec se contredirait.
- Aucun changement de `viewmodel` ni de rapport : les filtres EUR existants deviennent cohérents avec
  ce que la saisie accepte.
- Le seul profil d'exemple en devise étrangère, `generic-usd-csv` (`examples/ledger/importers.toml`,
  `currency = "USD"`), devient `generic-alt-csv` en EUR : sous cette décision, il ne pourrait plus rien
  écrire. Signalé, hors périmètre : un `importers.toml` **utilisateur** en devise étrangère (refus
  explicite à décider), et la conversion/valorisation.

## Ordre d'archive

Ce change modifie `Fidélité de l'édition` **après** `preserver-metadonnees-postings` : son delta
recopie la version qui inclut les métadonnées et les commentaires de posting. Il doit donc être
archivé après lui, sinon les deux deltas se recouvrent et l'un écrase l'autre.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `saisir-transaction` : `Montants et devises` (euro uniquement) et `Fidélité de l'édition` (édition
  d'une transaction étrangère refusée).

## Impact

- `crates/rpa-gui/src/saisie.rs` : `erreurs` (refus nommant la devise) ; `parse_montant` inchangé.
- `crates/rpa-gui/tests/saisie.rs` : scénario de refus ; les tests multi-devises existants deviennent
  des tests de refus, et `edition_conserve_devise_prix_et_cout` perd son marqueur de scénario supprimé.
- `README.md` : ce que l'écran Saisie accepte (euro), et ce qu'il advient d'une transaction étrangère.
- Format du ledger : inchangé. Aucun writer touché, aucune migration des transactions existantes.
- `openspec/GAPS.md` : l'écart multi-devises (« la saisie accepte, les soldes filtrent ») passe en
  historique, avec ce qui reste explicitement hors périmètre.
