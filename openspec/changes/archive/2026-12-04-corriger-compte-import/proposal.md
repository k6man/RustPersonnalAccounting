# Proposal

## Why

`importer-releve` annonce des brouillons « à accepter, corriger ou ignorer ». L'écran Import
permet de corriger le libellé et d'ignorer une ligne, mais pas de corriger le **compte de
contrepartie** : la catégorie proposée par le profil (`Expenses:NonClasse` ou équivalent) part
telle quelle au ledger. C'est pourtant la correction la plus fréquente après un import, et elle
impose aujourd'hui de rouvrir chaque transaction dans l'écran de saisie.

## What Changes

- Touche `c` : ouvre la correction du compte de contrepartie de la ligne sélectionnée, préremplie
  avec le compte proposé ; Entrée valide (un compte vide conserve l'ancien), Échap annule.
- La colonne « Compte cible » devient « Contrepartie » et affiche le compte qui sera écrit pour
  la contrepartie (le compte du profil est déjà rappelé dans l'en-tête).
- Un compte saisi qui n'existe pas/est fermé est refusé par la validation existante du writer :
  le ledger reste inchangé et le motif est affiché.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `importer-releve` : la correction d'un brouillon couvre le libellé **et** le compte de
  contrepartie.

## Impact

- **Crates touchées** : `household-gui` (`views/import.rs`, tests `gui_tui.rs`).
- **Écriture** : inchangée (même `Brouillon` → writer, pré-vérification et atomicité).
- **Raccourcis** : `c` ajouté à la barre d'aide de l'écran Import.
