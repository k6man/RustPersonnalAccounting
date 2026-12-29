# Spec Delta

## Purpose

Permet à l'utilisateur de naviguer dans l'application GUI egui : changer d'écran via des onglets cliquables, revenir au tableau de bord, quitter proprement la fenêtre, et faire tourner plusieurs instances simultanées avec synchronisation du ledger.

## ADDED Requirements

### Requirement: Navigation par onglets cliquables
Le système SHALL proposer neuf écrans — Tableau de bord, Journal, Saisie, Budget, Rapports, Graphiques, Git, Import, Épargne / Allocations — accessibles par clic sur la barre d'onglets en haut de la fenêtre.

#### Scenario: Clic sur un onglet
- **WHEN** l'utilisateur clique sur l'onglet « Journal » dans la barre du haut
- **THEN** l'écran Journal s'affiche à la place de l'écran précédent

#### Scenario: Onglet actif visuel
- **WHEN** l'application affiche un écran
- **THEN** l'onglet correspondant est visuellement mis en évidence dans la barre du haut

### Requirement: Clic droit pour détacher un onglet
Le système SHALL lancer un nouveau processus de l'application dédié à l'onglet sur lequel l'utilisateur fait un clic droit, en définissant la variable d'environnement `COMPTA_ECRAN` avec le nom de l'onglet. Un clic gauche sur un onglet change l'onglet actif dans la même fenêtre.

#### Scenario: Clic gauche change l'onglet
- **WHEN** l'utilisateur clique sur l'onglet « Budget » dans la barre du haut
- **THEN** l'écran Budget s'affiche dans la même fenêtre

#### Scenario: Clic droit détache un onglet
- **WHEN** l'utilisateur fait un clic droit sur l'onglet « Journal » dans la barre du haut
- **THEN** un nouveau processus de l'application est lancé avec `COMPTA_ECRAN=journal`, affichant l'écran Journal dans une nouvelle fenêtre

#### Scenario: Clic droit récursif
- **WHEN** l'utilisateur fait un clic droit sur un onglet dans une instance déjà dédiée (ex: instance avec `COMPTA_ECRAN=journal`)
- **THEN** un nouveau processus est lancé avec la même variable d'environnement, créant une nouvelle instance indépendante

### Requirement: Retour au tableau de bord
Le système SHALL ramener au Tableau de bord lorsque l'utilisateur clique sur un bouton « Retour » ou utilise un raccourci dédié, depuis n'importe quel écran autre que le tableau de bord.

#### Scenario: Bouton retour
- **WHEN** l'utilisateur est sur l'écran Journal et clique sur le bouton « ← Tableau de bord »
- **THEN** l'écran Tableau de bord s'affiche

### Requirement: Quitter l'application
Le système SHALL fermer la fenêtre et terminer l'application lorsque l'utilisateur clique sur le bouton de fermeture de la fenêtre ou utilise `q` / Ctrl+C depuis n'importe quel écran (sauf lors d'une saisie de texte active).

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

### Requirement: Multi-instance
Le système SHALL permettre de lancer plusieurs instances de l'application simultanément, chacune dans sa propre fenêtre, pour afficher différents écrans côte à côte.

#### Scenario: Deux instances simultanées
- **WHEN** l'utilisateur lance deux instances de l'application
- **THEN** deux fenêtres indépendantes s'affichent, chacune avec son propre écran actif

#### Scenario: Organisation libre des fenêtres
- **WHEN** l'utilisateur a plusieurs instances ouvertes
- **THEN** chaque fenêtre peut afficher n'importe quel écran, indépendamment des autres

### Requirement: Lock fichier pour les écritures
Le système SHALL sérialiser les écritures dans le ledger entre instances via un lock fichier : une instance doit acquirer le lock avant d'écrire et le libérer après.

#### Scenario: Écriture exclusive
- **WHEN** une instance écrit dans le ledger pendant qu'une autre instance tente aussi d'écrire
- **THEN** la seconde instance attend que le lock soit libéré avant d'écrire

#### Scenario: Libération du lock
- **WHEN** une instance termine son écriture
- **THEN** le lock fichier est libéré permettant à l'instance suivante d'écrire

### Requirement: Synchronisation via watcher
Le système SHALL surveiller les fichiers du ledger et se recharger automatiquement lorsque ces fichiers sont modifiés par une autre instance ou par un outil externe.

#### Scenario: Rechargement auto
- **WHEN** une autre instance modifie le ledger (ex: nouvelle transaction)
- **THEN** l'instance surveillante recharge automatiquement ses données et met à jour l'affichage

#### Scenario: Débounce du watcher
- **WHEN** plusieurs modifications surviennent rapidement sur le ledger
- **THEN** le rechargement est groupé avec un debounce pour éviter les rafales
