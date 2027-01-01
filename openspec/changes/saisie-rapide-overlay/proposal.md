# Proposal: Saisie rapide en overlay dans le Journal

## Why

L'onglet Saisie dédié force des allers-retours entre le Journal (consultation) et la Saisie (édition), cassant le contexte de l'utilisateur. Une saisie rapide directement depuis le Journal, sans changer d'onglet, améliore le flux de travail. Simultanément, l'onglet Saisie est redondant avec cette fonctionnalité et peut être remplacé par un onglet Configuration pour éditer les préférences de l'application.

## What Changes

- **Overlay de saisie dans le Journal** : une touche `n` ouvre un formulaire complet en overlay, permettant de saisir une transaction sans quitter l'onglet Journal
- **Flag à droite de la Date** : la ligne Date et Flag sont fusionnées sur une même ligne pour gagner de la place
- **Flag par défaut `!`** : les nouvelles transactions sont créées en état "à vérifier" plutôt que "validé"
- **Compte d'équilibrage pré-rempli** : la deuxième ligne de posting est pré-remplie avec `compte_equilibrage_defaut` depuis la configuration
- **Tags et Liens repliables** : une section repliable (touche `Ctrl+E`) pour masquer/afficher les champs Tags et Liens
- **Suppression de l'onglet Saisie** : l'onglet dédié est supprimé, remplacé par l'overlay dans le Journal
- **Nouvel onglet Configuration** : un 9ème onglet permet d'éditer le fichier `config.toml` (chemin du ledger, compte d'équilibrage par défaut, profil d'import, rollover)
- **Validation du compte d'équilibrage** : le compte configuré est validé avant sauvegarde

## Capabilities

### New Capabilities

- `regler-application` (modifié) : ajout d'un onglet Configuration pour éditer les préférences

### Modified Capabilities

- `naviguer-application` : composition des 9 onglets change (Saisie supprimé, Configuration ajouté)
- `parcourir-journal` : nouvelle requirement pour la saisie rapide en overlay (touche `n`)
- `saisir-transaction` : le formulaire de saisie est déplacé en overlay dans le Journal, avec pré-remplissage du compte d'équilibrage et champs repliables

## Impact

- **Crates GUI** (`rpa-gui`) :
  - `app.rs` : suppression de `Onglet::Saisie`, ajout de `Onglet::Configuration`, gestion de l'overlay
  - `views/journal.rs` : ajout de l'overlay de saisie
  - `views/saisie.rs` : adaptation pour l'overlay (layout compact, champs repliables)
  - Nouveau `views/configuration.rs` pour l'onglet Config
- **Crates core** (`rpa-core`) :
  - Ajout du champ `compte_equilibrage_defaut` dans la configuration
  - Validation du compte d'équilibrage
- **Specs OpenSpec** : 4 capabilities modifiées (naviguer-application, parcourir-journal, saisir-transaction, regler-application)
- **Tests** : mise à jour des tests TUI pour l'overlay et le nouvel onglet
