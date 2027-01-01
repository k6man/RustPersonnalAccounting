# Design: Saisie rapide en overlay dans le Journal

## Context

Actuellement, l'application a 9 onglets dont un onglet Saisie dédié. Les utilisateurs doivent
alterner entre Journal (consultation) et Saisie (édition), ce qui casse le contexte. Le design
propose de :
1. Supprimer l'onglet Saisie
2. Ajouter un overlay de saisie dans l'onglet Journal (touche `n`)
3. Ajouter un onglet Configuration pour éditer les préférences

## Goals / Non-Goals

**Goals:**
- Permettre la saisie d'une transaction sans changer d'onglet
- Réduire le nombre de clics/touches pour les opérations courantes
- Centraliser l'édition des préférences dans un onglet dédié
- Préserver toutes les fonctionnalités existantes du formulaire de saisie

**Non-Goals:**
- Changer le format du ledger Beancount
- Modifier la logique métier de validation des transactions
- Ajouter de nouvelles fonctionnalités de reporting

## Decisions

### 1. Overlay vs onglet dédié

**Décision :** Overlay dans le Journal plutôt qu'onglet dédié.

**Rationale :** L'utilisateur reste dans le contexte du Journal, voit la liste pendant la saisie,
et peut annuler facilement avec Esc. C'est le pattern "Popup / overlay" recommandé par Ratatui.

**Alternatives considérées :**
- Garder l'onglet Saisie : force les allers-retours
- Split screen (Journal + Saisie côte à côte) : trop juste à 120 colonnes

### 2. Layout du formulaire dans l'overlay

**Décision :** Flag à droite de Date sur la même ligne, Tags/Liens repliables.

**Rationale :** Gagne de la place verticalement (5 lignes au lieu de 6), Date et Flag sont
logiquement liés. Les champs Tags/Liens sont moins utilisés au quotidien, donc repliables.

**Alternative considérée :** Tous les champs sur des lignes séparées (6 lignes).

### 3. Compte d'équilibrage pré-rempli

**Décision :** La 2ème ligne de posting est pré-remplie avec `compte_equilibrage_defaut` de la config.

**Rationale :** Réduit la saisie manuelle, guide l'utilisateur vers la bonne structure de transaction.
L'utilisateur peut modifier si besoin.

**Alternative considérée :** Laisser l'utilisateur saisir manuellement le compte d'équilibrage.

### 4. Nouvel onglet Configuration

**Décision :** Onglet dédié pour éditer `config.toml`.

**Rationale :** Centralise l'édition des préférences, avec validation en temps réel. Remplace
l'onglet Saisie supprimé, gardant 9 onglets au total.

**Champs éditables :** chemin_ledger, compte_equilibrage_defaut, profil_import_defaut, rollover.

### 5. Flag par défaut `!`

**Décision :** Nouvelles transactions créées avec flag `!` (à vérifier).

**Rationale :** Sécurité : l'utilisateur revoit la transaction avant de la valider (`*`).

**Alternative considérée :** Flag `*` par défaut (validé directement).

## Risks / Trade-offs

- **Complexité de l'overlay** : Le formulaire complet en overlay peut être à l'étroit sur petits
  terminaux → Mitigation : layout responsive, champs repliables
- **État de l'overlay** : Gestion de l'état (ouvert/fermé, brouillon en cours) → Mitigation :
  réutilisation de l'existant `UiState` de saisie
- **Validation du compte d'équilibrage** : Doit vérifier que le compte existe et est ouvert →
  Mitigation : réutilisation de `completer_comptes` et validation au moment de la sauvegarde
- **Migration** : Les utilisateurs habitués à l'onglet Saisie doivent changer leurs habitudes →
  Mitigation : la touche `n` est disponible depuis n'importe quel écran (comportement global)
