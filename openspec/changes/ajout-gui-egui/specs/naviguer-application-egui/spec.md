# Spec Delta

## Purpose

Permet à l'utilisateur de naviguer dans l'application GUI egui : changer d'écran via des onglets cliquables, revenir au tableau de bord, et quitter proprement la fenêtre.

## ADDED Requirements

### Requirement: Navigation par onglets cliquables
Le système SHALL proposer neuf écrans — Tableau de bord, Journal, Saisie, Budget, Rapports, Graphiques, Git, Import, Épargne / Allocations — accessibles par clic sur la barre d'onglets en haut de la fenêtre.

#### Scenario: Clic sur un onglet
- **WHEN** l'utilisateur clique sur l'onglet « Journal » dans la barre du haut
- **THEN** l'écran Journal s'affiche à la place de l'écran précédent

#### Scenario: Onglet actif visuel
- **WHEN** l'application affiche un écran
- **THEN** l'onglet correspondant est visuellement mis en évidence dans la barre du haut

### Requirement: Retour au tableau de bord
Le système SHALL ramener au Tableau de bord lorsque l'utilisateur clique sur un bouton « Retour » ou utilise un raccourci dédié, depuis n'importe quel écran autre que le tableau de bord.

#### Scenario: Bouton retour
- **WHEN** l'utilisateur est sur l'écran Journal et clique sur le bouton « ← Tableau de bord »
- **THEN** l'écran Tableau de bord s'affiche

### Requirement: Quitter l'application
Le système SHALL fermer la fenêtre et terminer l'application lorsque l'utilisateur clique sur le bouton de fermeture de la fenêtre ou utilise `q` / Ctrl+C depuis n'importe quel écran (saufDuring active text input).

#### Scenario: Fermeture fenêtre
- **WHEN** l'utilisateur clique sur le bouton X de la fenêtre
- **THEN** l'application se ferme proprement

#### Scenario: Touche q
- **WHEN** l'utilisateur appuie sur `q` alors qu'aucun champ texte n'a le focus
- **THEN** l'application se ferme

### Requirement: Retour utilisateur (flash)
Le système SHALL afficher un message de retour en bas de fenêtre : un succès disparaît après 4 secondes, une erreur reste affichée jusqu'à ce qu'un autre message la remplace.

#### Scenario: Succès éphémère
- **WHEN** l'utilisateur sauvegarde une transaction avec succès
- **THEN** un message « Transaction sauvegardée » s'affiche en bas et disparaît après 4 secondes

#### Scenario: Erreur persistante
- **WHEN** une erreur survient (ex: ledger introuvable)
- **THEN** le message d'erreur reste affiché jusqu'à ce qu'une autre action le remplace
