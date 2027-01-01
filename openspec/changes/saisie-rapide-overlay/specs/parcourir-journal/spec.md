# Spec Delta: parcourir-journal

## ADDED Requirements

### Requirement: Saisie rapide en overlay
Le système SHALL permettre de saisir une nouvelle transaction sans quitter l'onglet Journal, via un
overlay ouvert par la touche `n`. L'overlay affiche le formulaire complet (Date, Flag, Tiers, Libellé,
Tags, Liens, Postings) avec le Flag positionné à droite de la Date sur la même ligne. Le Flag est
initialisé à `!` (à vérifier). La deuxième ligne de posting est pré-remplie avec le compte d'équilibrage
par défaut depuis la configuration. Les champs Tags et Liens sont repliables via `Ctrl+E`.

#### Scenario: Ouverture de l'overlay
- **WHEN** l'utilisateur presse `n` dans l'onglet Journal
- **THEN** l'overlay de saisie s'ouvre avec un brouillon vierge daté du jour et flag `!`

#### Scenario: Flag à droite de la Date
- **WHEN** l'overlay est affiché
- **THEN** les champs Date et Flag sont sur la même ligne, Flag à droite de Date

#### Scenario: Compte d'équilibrage pré-rempli
- **WHEN** l'utilisateur ajoute une deuxième ligne de posting
- **THEN** le compte est pré-rempli avec `compte_equilibrage_defaut` de la configuration

#### Scenario: Repli des champs Tags et Liens
- **WHEN** l'utilisateur presse `Ctrl+E` dans l'overlay
- **THEN** la section Tags et Liens est repliée ou déployée

#### Scenario: Fermeture par Échap
- **WHEN** l'utilisateur presse Échap dans l'overlay
- **THEN** l'overlay se ferme sans écrire et le Journal redevient actif

#### Scenario: Enregistrement depuis l'overlay
- **WHEN** l'utilisateur actionne « Enregistrer » (Entrée sur le champ Postings)
- **THEN** la transaction est écrite et l'overlay se ferme, retour au Journal
