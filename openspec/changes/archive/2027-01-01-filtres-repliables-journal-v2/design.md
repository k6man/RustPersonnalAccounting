# Design: Filtres en overlay et hints clavier dans le Journal

## Context

Le Journal actuel affiche :
- 5 lignes de filtres toujours visibles (7 champs avec bordures)
- Des boutons `[Modifier]` et `[Supprimer]` dans la barre d'action

Cette disposition consomme trop d'espace vertical et les boutons sont redondants avec les
raccourcis clavier. Les filtres doivent être accessibles via un **overlay** (popup centré),
comme l'overlay de saisie.

## Goals / Non-Goals

**Goals:**
- Afficher les filtres dans un overlay au lieu d'une barre permanente
- Supprimer les boutons redondants avec les raccourcis clavier
- Afficher les raccourcis de manière discoverable via des hints texte

**Non-Goals:**
- Modifier la logique de filtrage existante
- Changer les raccourcis clavier (Entrée, Suppr, /, r)
- Ajouter de nouveaux filtres

## Decisions

### 1. Overlay de filtres vs barre repliable

**Décision :** Overlay de filtres (popup centré), pas de barre repliable.

**Rationale :** Cohérent avec l'overlay de saisie. L'overlay est ouvert par `/`, fermé par
`Esc` ou clic extérieur. Les filtres restent appliqués même quand l'overlay est fermé.
Pattern Ratatui recommandé ("Popup / overlay").

**Alternative considérée :** Barre de filtres repliable (implémentée puis abandonnée).

### 2. Suppression des boutons

**Décision :** Supprimer les boutons `[Modifier]` et `[Supprimer]`, afficher des hints clavier.

**Rationale :** Les raccourcis clavier existent déjà (Entrée, Suppr). Les boutons prennent de
la place et sont redondants. Les hints texte sont plus discrets et informatifs.

### 3. Structure de l'état

**Décision :** Ajouter un champ `filtres_overlay: bool` dans `journal::UiState`.

**Rationale :** Simple booléen pour l'état ouvert/fermé de l'overlay. `/` toggle l'état.

## Risks / Trade-offs

- **Découverte des filtres** : Les utilisateurs ne verront pas les filtres par défaut →
  Mitigation : badge "FILTRE ACTIF" + hint "/ pour filtrer" dans la barre du bas
- **Conflit avec `/` existant** : `/` active l'édition du filtre texte →
  Mitigation : `/` ouvre l'overlay de filtres complet
