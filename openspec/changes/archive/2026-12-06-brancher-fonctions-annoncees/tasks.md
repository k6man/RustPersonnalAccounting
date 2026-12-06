# Tasks

## 1. Année budgétaire : navigation (M1)

- [x] 1.1 `UiState.annee` pilote l'année affichée : `[` / `]` changent d'année parmi les années
      budgétées ∪ {année civile, année civile + 1}, bornées ; `←`/`→` restent les mois — vérifier :
      `cargo test -p rpa-gui --test gui_tui budget_annee`
- [x] 1.2 Une année sans directive affiche « Aucun budget pour AAAA » (plus de zone vide) et la
      duplication reste accessible — vérifier : test de rendu correspondant
- [x] 1.3 L'année ne change pas pendant l'édition d'une cellule ou d'un commentaire — vérifier :
      test de routage clavier

## 2. Année budgétaire : duplication (M1)

- [x] 2.1 `g` ouvre une modale pourcentage / pas (préremplis `0` et `0,01`, `Decimal`), cible
      `annee + 1` affichée ; Entrée envoie `Command::GenererAnnee`, Échap n'envoie rien — vérifier :
      `cargo test -p rpa-gui --test gui_tui duplication`
- [x] 2.2 Refus avant écriture si l'année cible a déjà des directives ou un fichier ; pas ≤ 0 refusé ;
      message affiché, rien écrit — vérifier : tests unitaires de la modale
- [x] 2.3 Le worker renvoie `LoadOutcome::EcritBudget` pour la génération ; l'app reste sur Budget et
      affiche l'année cible rechargée — vérifier : test de worker/outcome
- [x] 2.4 Supprimer `traiter_action_saisie/journal/budget/graphiques/git` et leurs
      `#[expect(dead_code)]`, en gardant le routage inline équivalent — vérifier : `clippy -D warnings`

## 3. Rollover affiché et basculable (M1)

- [x] 3.1 `R` bascule la préférence de la famille de la ligne sélectionnée via la config et affiche un
      flash ; échec de sauvegarde → flash d'erreur, aucune bascule optimiste — vérifier : test de la
      vue + test de config existant
- [x] 3.2 Les lignes des familles actives portent une marque et le pied de l'écran affiche le
      disponible cumulé du mois sélectionné (`rollover_de(...).disponible`) — vérifier : test de rendu
      avec une famille active

## 4. Autocomplétion de la Saisie (M2)

- [x] 4.1 État `Completion` (champ, posting, candidats, sélection) recalculé à chaque frappe du champ
      Tiers et du compte d'un posting, avec la date du brouillon — vérifier :
      `cargo test -p rpa-gui --test gui_tui saisie_completion`
- [x] 4.2 ↑/↓ parcourent, Tab/Entrée insèrent (remplacement complet, curseur en fin), Échap ferme sans
      `Action::Annuler` ; sans liste, Tab/Entrée inchangés — vérifier : tests de touche
- [x] 4.3 Popup dessiné sous le champ (`Clear` + liste, hauteur bornée) et lisible dans le buffer —
      vérifier : test de rendu avec des comptes et des tiers réels dans la fixture

## 5. Courbe du patrimoine (M3)

- [x] 5.1 Bloc `Length(6)` du tableau de bord : sparkline normalisée min–max, premier et dernier mois,
      valeur finale ; série vide → « Aucune donnée » ; masqué si `area.height < 34` — vérifier :
      `cargo test -p rpa-gui --test gui_tui courbe`
- [x] 5.2 `courbe_patrimoine` conserve les 24 **derniers** points du ledger (fin au dernier mois
      transactionné) — vérifier : test viewmodel > 24 mois, marqueur
      `// spec: consulter-tableau-de-bord/Courbe du patrimoine/Historique long`

## 6. Écran Rapports (M15)

- [x] 6.1 Layout à quatre blocs (synthèse, heatmap, comparaison N/N−1, tableau mensuel) — vérifier :
      test de rendu 100×40 sans panic
- [x] 6.2 Heatmap catégories × 12 mois triée par total décroissant, glyphes par quartiles, en-têtes de
      mois corrects — vérifier : test de buffer (catégorie et titre visibles)
- [x] 6.3 Comparaison N vs N−1 (`Mois | N | N−1 | Écart | %`) et message quand N−1 est absente —
      vérifier : test de rendu avec `depenses_annee_precedente: None`
- [x] 6.4 « Jui » → « Juil » dans `views/rapports.rs` et `views/budget.rs` — vérifier : test de buffer

## 7. Écran Git : statut et renommages (M4)

- [x] 7.1 `FichierStatut.origine: Option<String>` ; `statut()` active les deux détections de
      renommage et remplit `origine` ; liste triée par chemin — vérifier :
      `cargo test -p rpa-git renommage`
- [x] 7.2 `resume_diff` déduplique les renommages (`find_similar`) — vérifier : test de résumé à un
      fichier
- [x] 7.3 Mettre à jour les littéraux `FichierStatut` des tests existants (`origine: None`) —
      vérifier : `cargo test -p rpa-git`
- [x] 7.4 Bande « Statut des fichiers » (état, chemin, `ancien → nouveau`), sélection et défilement
      bornés, conflits toujours bloquants — vérifier : tests de rendu et de touches

## 8. Journal : total général et boutons

- [x] 8.1 Ligne d'info : total filtré / total général (nombre de transactions) — vérifier : test de
      buffer avec et sans filtre
- [x] 8.2 Barre d'action `[ Modifier ]` / `[ Supprimer ]` sur la transaction sélectionnée, zones
      cliquables absentes si la page est vide, modale de confirmation réutilisée — vérifier : tests
      de zones et d'action
- [x] 8.3 Un clic sur une ligne sélectionne l'index du ledger visé et n'ouvre plus l'éditeur —
      vérifier : test de `ActionClique::JournalLigne`
- [x] 8.4 Mettre à jour les tests de zones existants (nombre et ordre) — vérifier :
      `cargo test -p rpa-gui --test gui_tui journal`

## 9. Vérification et documentation

- [x] 9.1 Marqueurs `// spec:` sur chaque scénario ajouté, puis régénérer la dette (`just
      verifier-specs-dette`) : elle ne doit que rétrécir — vérifier : `just verifier-specs`
- [x] 9.2 Mettre à jour les commentaires de module et de vue qui décrivent l'ancien comportement
      (placeholder `g`, `_rollover_actif`, écran Git sans fichiers) — vérifier : plus de commentaire
      faux
- [x] 9.3 `just check` complet — vérifier : vert

## Workflow follow-up

- Passer l'archive (`openspec archive brancher-fonctions-annoncees`) dans le dernier commit du change,
  avec les `tasks.md` cochés.
