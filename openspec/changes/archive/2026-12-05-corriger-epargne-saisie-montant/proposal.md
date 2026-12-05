# Proposal

## Why

La saisie du montant d'une enveloppe d'épargne (`views/epargne_allocations.rs:312`) fait
`montant_str.parse::<Decimal>()` sans normaliser la virgule décimale : `1 200,50` est refusé
alors que l'écran Budget accepte déjà cette écriture française. Aucun contrôle de signe n'est
fait non plus : un montant négatif est accepté et transmis au writer, alors qu'une allocation
négative n'a pas de sens dans le modèle (somme des enveloppes, non alloué = disponible − alloué).

## What Changes

- Le montant saisi accepte la virgule décimale (et les espaces de milliers de l'affichage
  français) comme les autres écrans de saisie.
- Un montant négatif est refusé à la validation, avec un message dans la barre d'édition ; aucune
  écriture n'est demandée.
- Un montant invalide reste en édition (comportement actuel conservé) et affiche un motif.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `epargne-allocations` : le requirement « Écriture d'une allocation (création ou mise à jour) »
  précise le format de montant accepté (virgule, milliers) et le refus des montants négatifs.

## Impact

- **Crates touchées** : `household-gui` (`views/epargne_allocations.rs`), tests `gui_tui.rs`.
- **Format ledger** : inchangé (`custom "allocation" "Nom" montant EUR`).
- **Données existantes** : aucune migration ; les enveloppes déjà négatives restent lisibles.
