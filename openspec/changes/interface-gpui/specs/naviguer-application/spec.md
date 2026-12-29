# Spec Delta: naviguer-application

## MODIFIED Requirements

### Requirement: Écran unique à onglets
Le système SHALL proposer neuf écrans — Tableau de bord, Journal, Saisie, Budget, Rapports,
Graphiques, Git, Import, Épargne / Allocations — accessibles par Ctrl+1..9 ou F1..F9 et par clic sur
la barre du haut. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: Changement d'écran
- **WHEN** l'utilisateur presse F4 en mode TUI
- **THEN** l'écran Budget devient actif

#### Scenario: Dernier écran
- **WHEN** l'utilisateur presse Ctrl+9 ou F9 en mode TUI
- **THEN** l'écran Épargne / Allocations devient actif

### Requirement: Esc ne quitte jamais
Le système SHALL ramener au Tableau de bord sur Esc ; seuls `q` et Ctrl+C quittent l'application. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: Esc depuis le Journal
- **WHEN** Esc est pressé sur le Journal en mode TUI
- **THEN** le Tableau de bord s'affiche et l'application reste ouverte

### Requirement: Routage clavier par priorité
Le système SHALL router les touches dans l'ordre : modale de confirmation, Ctrl+1..9/F1..F9, écran actif, commandes globales. `q` et Ctrl+C priment sur l'écran sauf saisie de texte active ; pour `r`, `l` et `n`, une commande locale de l'écran prime sur la globale. Les champs texte de la Saisie, le champ message de Git et les éditeurs consomment toutes les touches lorsqu'ils ont le focus, lettres comprises. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: Lettre tapée dans un champ
- **WHEN** l'utilisateur tape `q` dans un champ texte de la Saisie en mode TUI
- **THEN** le caractère est inséré et l'application ne quitte pas

#### Scenario: Commande locale prioritaire
- **WHEN** `r` puis `l` sont pressés sur le Journal hors édition de filtre en mode TUI
- **THEN** `r` réinitialise les filtres sans recharger le ledger, puis `l` ouvre le panneau Ledger

#### Scenario: Commande globale de repli
- **WHEN** `n` est pressé sur le Tableau de bord en mode TUI
- **THEN** l'écran Saisie s'ouvre avec un brouillon vierge

### Requirement: Filtrage des événements clavier
Le système SHALL ne traiter que les événements `KeyEventKind::Press`, pour ne pas doubler les touches
sur les terminaux émettant Press et Release. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: Press puis Release
- **WHEN** un terminal émet Press et Release pour une touche en mode TUI
- **THEN** la touche n'est traitée qu'une fois

### Requirement: Souris par zones enregistrées
Le système SHALL gérer la souris via des zones cliquables enregistrées au rendu, sans coordonnées codées en dur. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: Clic sur un onglet
- **WHEN** l'utilisateur clique sur un onglet de la barre du haut en mode TUI
- **THEN** l'écran correspondant devient actif

### Requirement: Affordance de test
Le système SHALL accepter `COMPTA_ECRAN=<ecran>` pour ouvrir uniquement l'écran demandé. **Ce requirement s'applique aux modes TUI et GPUI.**

#### Scenario: Capture d'un écran
- **WHEN** `COMPTA_ECRAN` est défini
- **THEN** l'écran indiqué s'ouvre au démarrage

### Requirement: Flash de retour utilisateur
Le système SHALL afficher en bas d'écran un flash : un succès disparaît après 4 s, une erreur reste
affichée jusqu'à ce qu'un autre message la remplace. **Ce requirement s'applique au mode TUI (`--tui`). En mode GPUI, les notifications будут sous forme de toasts natifs.**

#### Scenario: Succès
- **WHEN** une écriture réussit en mode TUI
- **THEN** le flash de succès disparaît après 4 s

#### Scenario: Erreur
- **WHEN** une écriture est refusée en mode TUI
- **THEN** le flash d'erreur reste affiché jusqu'au message suivant

### Requirement: Barre d'aide permanente
Le système SHALL afficher en bas d'écran, hors flash, une barre d'aide citant les neuf écrans
(`Ctrl+1..9` / `F1..F9`), `Esc` pour revenir au tableau de bord et `q` pour quitter. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: Aide affichée
- **WHEN** aucun flash ni échec n'occupe la ligne de pied en mode TUI
- **THEN** la barre d'aide mentionne `Ctrl+1..9` et `F1..F9`

### Requirement: Restauration du terminal
Le système SHALL restaurer le terminal — mode cooked, écran principal, curseur visible et capture
souris désactivée — à la sortie normale, sur erreur de démarrage et sur panic, chaque restauration
s'exécutant indépendamment des autres. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: Panic en cours d'exécution
- **WHEN** l'application panique alors que le terminal est en mode raw en mode TUI
- **THEN** le terminal revient en mode cooked et l'écran principal est rétabli avant la fin du processus

#### Scenario: Échec au démarrage
- **WHEN** l'initialisation du terminal échoue après `enable_raw_mode` en mode TUI
- **THEN** le mode cooked et l'écran principal sont rétablis, et l'erreur est affichée sans laisser le terminal corrompu

### Requirement: q quitte depuis tout écran
Le système SHALL quitter l'application sur `q` depuis chaque écran, sauf lorsqu'une saisie de texte est active, où `q` est inséré. Ctrl+C quitte toujours. **Ce requirement s'applique au mode TUI (`--tui`).**

#### Scenario: q depuis le Journal
- **WHEN** `q` est pressé sur le Journal hors édition de filtre en mode TUI
- **THEN** l'application se termine

#### Scenario: q dans un filtre du Journal
- **WHEN** `q` est pressé pendant l'édition d'un filtre du Journal en mode TUI
- **THEN** le caractère est inséré dans le filtre et l'application ne se termine pas

#### Scenario: q depuis l'Import
- **WHEN** `q` est pressé sur l'Import hors correction de libellé en mode TUI
- **THEN** l'application se termine

#### Scenario: q depuis Épargne
- **WHEN** `q` est pressé sur Épargne hors édition d'une enveloppe en mode TUI
- **THEN** l'application se termine
