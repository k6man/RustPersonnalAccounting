# Tasks

## 1. Filtres du journal

- [ ] 1.1 `views/journal.rs` : les champs `ChampFiltre::DateMin`/`DateMax`/`MontantMin`/`MontantMax`
      conservent le texte saisi (nouveaux tampons dans `UiState`), Backspace édite ce texte, le filtre
      n'est calculé qu'à partir d'une valeur complète — vérifier :
      `cargo test -p household-gui --test gui_tui journal_filtre_date` passe
- [ ] 1.2 `filters.rs` : parsing tolérant des montants (virgule décimale, espaces et espaces insécables
      de milliers) ; une saisie invalide ou incomplète laisse la borne inactive sans effacer le texte —
      vérifier : `cargo test -p household-gui filters` passe
- [ ] 1.3 Affichage : le champ actif montre le texte brut (pas la valeur reparsée) et une borne invalide
      n'est pas présentée comme active — vérifier : test de rendu du journal avec une date partielle

## 2. Souris et pagination du journal

- [ ] 2.1 Zones cliquables : décaler `ligne_y` de `TableState::offset()` pour que le clic vise la ligne
      effectivement affichée — vérifier : test de rendu/zone après défilement
- [ ] 2.2 Page↑ / Page↓ : sélection sur la première ligne de la nouvelle page (index de page, pas index
      global) — vérifier : `cargo test -p household-gui --test gui_tui journal_page` passe

## 3. Saisie et champs texte

- [ ] 3.1 `saisie.rs` : refuser un brouillon dont toutes les lignes renseignées ont un compte sans
      montant (« au moins un montant ») — vérifier : test unitaire `saisie` et test GUI d'un brouillon
      à une ligne sans montant
- [ ] 3.2 `views/saisie.rs` : router les caractères imprimables vers le champ actif avant le raccourci
      `+` ; `+` reste un raccourci hors champ texte — vérifier : test de frappe de « + » dans Libellé
- [ ] 3.3 `widgets/text_input.rs` : `move_forward` avance d'un caractère Unicode (`char_indices().nth(1)`
      ou équivalent) — vérifier : test unitaire flèche droite
- [ ] 3.4 `widgets/text_input.rs` : troncature d'affichage sur une frontière de caractère et largeur en
      colonnes (`UnicodeWidthStr`), jamais sur un octet — vérifier : test unitaire avec accent à la
      limite et message de commit long

## 4. Vérification

- [ ] 4.1 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [ ] 4.2 Marqueurs `// spec: …` au-dessus des tests des scénarios ajoutés, dette de traçabilité
      inchangée ou réduite — vérifier : `just verifier-specs`

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-journal-saisie-champs`) dans le dernier commit du change.
