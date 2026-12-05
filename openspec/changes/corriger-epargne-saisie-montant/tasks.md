# Tasks

## 1. Saisie du montant

- [ ] 1.1 Normaliser la saisie (virgule décimale, espaces de milliers) avant le parse `Decimal`
      — vérifier : `cargo test -p household-gui --test gui_tui epargne_montant`
- [ ] 1.2 Refuser un montant négatif avec un message dans la barre d'édition, sans écrire —
      vérifier : test d'état (aucune `Action::EcrireAllocation`)
- [ ] 1.3 Vérifier qu'un montant invalide reste en édition — vérifier : test d'état
- [ ] 1.4 `just check` complet — vérifier : vert

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-epargne-saisie-montant`) dans le dernier commit du change.
