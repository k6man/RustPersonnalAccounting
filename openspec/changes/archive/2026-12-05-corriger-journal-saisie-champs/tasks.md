# Tasks

## 1. Filtres du journal

- [x] 1.1 `views/journal.rs` : les champs `ChampFiltre::DateMin`/`DateMax`/`MontantMin`/`MontantMax`
      conservent le texte saisi (champs texte de `JournalFilter`), Backspace édite ce texte, le filtre
      n'est calculé qu'à partir d'une valeur complète — vérifié :
      `journal_filtre_date_conserve_la_frappe` vert
- [x] 1.2 `filters.rs` : parsing tolérant des montants (virgule décimale, espaces et espaces insécables
      de milliers) ; une saisie invalide ou incomplète laisse la borne inactive sans effacer le texte —
      vérifié : `montant_virgule_et_separateurs_de_milliers`, `borne_invalide_inactive_sans_masquer` verts
- [x] 1.3 Affichage : le champ montre le texte brut (pas la valeur reparsée) et une borne invalide
      n'est pas présentée comme active (`JournalFilter::actif` sur les bornes effectives) — vérifié :
      même test + assertion `!filtre.actif()` sur une date partielle

## 2. Souris et pagination du journal

- [x] 2.1 Zones cliquables : décaler `ligne_y` de `TableState::offset()` pour que le clic vise la ligne
      effectivement affichée — vérifié : `journal_zones_cliquables_suivent_le_defilement` vert
- [x] 2.2 Page↑ / Page↓ : sélection sur la première ligne de la nouvelle page (index de page, pas index
      global) — vérifié : `journal_page_down_et_up_selectionnent_la_tete` vert

## 3. Saisie et champs texte

- [x] 3.1 `saisie.rs` : refuser un brouillon dont toutes les lignes renseignées ont un compte sans
      montant (« au moins un montant ») — vérifié : `brouillon_refuse_comptes_sans_aucun_montant` et
      `saisie_refuse_un_brouillon_sans_aucun_montant` verts
- [x] 3.2 `views/saisie.rs` : router les caractères imprimables vers le champ actif avant le raccourci
      `+` ; `+` reste un raccourci hors champ texte — vérifié : `saisie_plus_est_du_texte_dans_le_libelle`
      vert ; les tests d'ajout de posting se placent désormais dans le champ Postings
- [x] 3.3 `widgets/text_input.rs` : `move_forward` avance d'un caractère Unicode — vérifié :
      `text_input_fleche_droite_avance_d_un_caractere` vert
- [x] 3.4 `widgets/text_input.rs` : troncature d'affichage sur une frontière de caractère et largeur en
      colonnes (`unicode-width`), jamais sur un octet — vérifié :
      `text_input_troncature_sur_frontiere_de_caractere` vert

## 4. Vérification

- [ ] 4.1 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [ ] 4.2 Marqueurs `// spec: …` au-dessus des tests des scénarios ajoutés, dette de traçabilité
      inchangée ou réduite — vérifier : `just verifier-specs`

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-journal-saisie-champs`) dans le dernier commit du change.
