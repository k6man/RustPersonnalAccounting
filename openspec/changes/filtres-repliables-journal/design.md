# Design: Filtres repliables et hints clavier dans le Journal

## Context

Le Journal actuel affiche :
- 5 lignes de filtres toujours visibles (7 champs avec bordures)
- Une ligne d'info avec le résumé des transactions
- Des boutons `[Modifier]` et `[Supprimer]` dans la barre d'action

Cette disposition consomme trop d'espace vertical et les boutons sont redondants avec les
raccourcis clavier.

## Goals / Non-Goals

**Goals:**
- Réduire l'espace vertical occupé par les filtres (5 lignes → 1 ligne repliée)
- Supprimer les boutons redondants avec les raccourcis clavier
- Afficher les raccourcis de manière discoverable via des hints texte

**Non-Goals:**
- Modifier la logique de filtrage existante
- Changer les raccourcis clavier (Entrée, Suppr, /, r)
- Ajouter de nouveaux filtres

## Decisions

### 1. Filtres repliables vs filters overlay

**Décision :** Barre de filtres repliable (pas un overlay).

**Rationale :** Plus simple à implémenter que l'overlay, garde le contexte visuel du Journal.
La touche `/` est déjà utilisée pour activer l'édition du filtre texte — on l'étend pour
déployer/replier la barre complète.

**Alternative considérée :** Overlay de filtres (comme l'overlay de saisie).

### 2. Suppression des boutons

**Décision :** Supprimer les boutons `[Modifier]` et `[Supprimer]`, afficher des hints clavier.

**Rationale :** Les raccourcis clavier existent déjà (Entrée, Suppr). Les boutons prennent de
la place et sont redondants. Les hints texte sont plus discrets et informatifs.

**Alternative considérée :** Garder les boutons mais les rendre plus compacts.

### 3. Structure de l'état

**Décision :** Ajouter un champ `filtres_deployes: bool` dans `journal::UiState`.

**Rationale :** Simple booléen, pas besoin de structure complexe. `/` toggle l'état.

## Risks / Trade-offs

- **Découverte des filtres** : Les utilisateurs ne verront pas les filtres par défaut →
  Mitigation : badge "FILTRE ACTIF" + hint "/ pour filtrer" dans la barre du bas
- **Conflit avec `/` existant** : `/` active l'édition du filtre texte →
  Mitigation : `/` déploie la barre ET active l'édition du premier champ
