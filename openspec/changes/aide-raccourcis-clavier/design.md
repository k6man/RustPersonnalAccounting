# Design: Système d'aide contextuelle des raccourcis clavier

## Context

L'application a de nombreux raccourcis clavier, spécifiques à chaque onglet. Ils sont partiellement
découvrables via la barre d'aide du bas, mais insuffisants. Un système d'aide contextuelle (`?`)
permet d'afficher tous les raccourcis de l'onglet courant à la demande.

## Goals / Non-Goals

**Goals:**
- Fournir une aide contextuelle complète pour chaque onglet
- Rendre les raccourcis découvrables sans documentation externe
- Suivre le pattern TUI standard (touche `?` pour help)

**Non-Goals:**
- Modifier les raccourcis existants
- Ajouter de nouveaux raccourcis
- Remplacer la barre d'aide permanente du bas

## Decisions

### 1. Overlay modale vs panneau latéral

**Décision :** Overlay modale centrée.

**Rationale :** Pattern TUI standard, ne perturbe pas le layout principal, facile à fermer.

**Alternative considérée :** Panneau latéral permanent (consommerait de la place).

### 2. Structure des raccourcis par onglet

**Décision :** Chaque vue d'onglet expose une fonction `raccourcis()` retournant une liste
structurée de (touche, description, catégorie).

**Rationale :** Séparation des responsabilités — chaque onglet connaît ses propres raccourcis.
Évite une table centrale qui serait difficile à maintenir.

**Structure de données :**
```rust
struct Raccourci {
    touche: String,      // "Entrée", "Suppr", "Ctrl+E"
    description: String, // "Modifier la transaction"
    categorie: Categorie, // Navigation, Actions, Filtres, Global
}
```

### 3. Raccourcis globaux

**Décision :** Les raccourcis globaux (Esc, q, ?, Ctrl+1..9) sont affichés dans une section
"Global" séparée, presente sur tous les onglets.

**Rationale :** Cohérence — l'utilisateur sait toujours comment revenir en arrière ou quitter.

### 4. Priorité du routage clavier

**Décision :** `?` est traité après la modale de confirmation mais avant le routage de l'onglet
actif. Il ne fonctionne pas dans les champs texte.

**Rationale :** `?` est une commande globale d'aide, doit être accessible depuis n'importe quel
écran sauf pendant la saisie de texte.

## Risks / Trade-offs

- **Maintenance** : Ajouter un raccourcis nécessite de mettre à jour la liste dans la vue →
  Mitigation : tests automatisés qui vérifient la cohérence entre routage et liste d'aide
- **Espace vertical** : L'overlay d'aide peut être long sur petits terminaux →
  Mitigation : layout scrollable si nécessaire
- **Conflit avec `?` dans les champs texte** : `?` doit être inséré comme caractère normal →
  Mitigation : `?` n'ouvre l'aide que hors champ texte (comportement existant pour `q`)
