# Tasks

## 1. Part propre d'un parent

- [ ] 1.1 Grille : exposer la part propre d'une ligne parente (`budget agrégé − somme des budgets
      des enfants`) sans changer l'agrégat affiché — vérifier :
      `cargo test -p household-budget --test pure_budget` passe avec un test
      « agrégat 50 = 30 propres + 20 enfant »
- [ ] 1.2 `views::budget` : préremplir l'éditeur avec la part propre et envoyer ce montant
      (`ActionBudget::Cellule`) — vérifier : test `budget_gui` d'édition d'un parent (50 → saisie 40
      → écriture de 40 sur la directive du parent, enfant à 20)
- [ ] 1.3 Lorsqu'un parent n'a aucun budget propre mais des enfants, l'édition écrit la valeur
      saisie comme part propre (aucun double comptage au recalcul) — vérifier : test de recalcul
      après écriture (`grille` reconstruite = agrégat attendu)

## 2. Édition d'une cellule sans casser la proratisation

- [ ] 2.1 Writer : `set_cell` vise la directive en vigueur au 1er (réécriture si datée du 1er,
      insertion `monthly` sinon), sans jamais réécrire une directive datée après le 1er —
      vérifier : `cargo test -p household-budget --test writer_budget`
- [ ] 2.2 Vue : préremplir avec le montant brut de la directive visée (helper de grille ou de
      view-model), pas avec `GridCell::budgeted` — vérifier : valider sans changer un mois à
      supersession laisse le fichier identique octet pour octet (test dédié)
- [ ] 2.3 Vue : marquer « mois mixte » et avertir avant écriture quand une directive prend effet
      après le 1er — vérifier : test d'état (avertissement visible, commande non envoyée avant
      confirmation)

## 3. Devise

- [ ] 3.1 Writer : `set_cell` prend la devise en paramètre, la compare dans le match et la réutilise
      à l'insertion (`budget_directive`) au lieu de `EUR` codé en dur — vérifier :
      `cargo test -p household-budget --test writer_budget` avec un cas USD
- [ ] 3.2 `Command::CelluleBudget` et `ActionBudget::Cellule` transportent la devise de la ligne ;
      l'écran distingue deux lignes de même compte (`compte (devise)`) — vérifier : `cargo test -p
      household-gui --test budget_gui` passe
- [ ] 3.3 Deux directives même date/compte en devises différentes : l'édition de la ligne USD laisse
      la ligne EUR identique — vérifier : test dédié dans `writer_budget.rs`

## 4. Include d'année budgétaire

- [ ] 4.1 `ensure_include` reconnaît l'include exact, l'include suivi d'un commentaire et la
      couverture par `include "budgets/*.beancount"`, sans ajouter de doublon — vérifier :
      `cargo test -p household-budget --test writer_budget`
- [ ] 4.2 Création d'une année avec un glob existant : le fichier d'année est écrit et
      `main.beancount` reste inchangé (pas de `Duplicate filename parsed`) — vérifier : test
      d'intégration sur ledger scratch, puis `rledger check` sur le scratch

## 5. Duplication d'année

- [ ] 5.1 Matérialiser la directive en vigueur au 1er janvier de l'année source (datée
      antérieurement) au 1er janvier de l'année cible, en plus des directives datées de l'année
      source — vérifier : `cargo test -p household-budget --test pure_budget` avec le cas
      « 2025-09 → janvier–juin 2026 budgétés »
- [ ] 5.2 `EmptySourceYear` ne se déclenche plus quand un budget est en vigueur sans directive
      propre à l'année ; la garde `Conflict` porte sur toute directive budgétaire datée de l'année
      cible — vérifier : tests `pure_budget` mis à jour
- [ ] 5.3 Vérifier l'ajustement en pourcentage et l'arrondi sur les directives matérialisées —
      vérifier : `cargo test -p household-budget --test pure_budget`

## 6. Robustesse et vérification

- [ ] 6.1 Rendu de la grille : plus de `defilement + visibles - 1` quand `visibles == 0` ;
      sélection bornée — vérifier : test de rendu `TestBackend` avec une zone de hauteur ≤ 7 sans
      panic
- [ ] 6.2 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [ ] 6.3 `openspec/GAPS.md` : si un écart de la revue est historisé, y ajouter le constat corrigé —
      vérifier : aucune entrée ouverte laissée pour ces comportements

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-budget-edition`) dans le dernier commit du change.
