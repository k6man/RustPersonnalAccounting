# Design

## 1. Année budgétaire : navigation, duplication, rollover (M1)

**Navigation.** `UiState.annee` devient la seule source de vérité de l'année affichée. Les années
proposées sont `directives_budget` (toutes les années présentes dans le ledger, y compris sans grille)
∪ `{année civile, année civile + 1}`, triées ; `[` et `]` prennent la précédente / suivante, bornées.
`←`/`→` restent les mois. Une année sans directives n'a pas de `grilles` : le rendu affiche
« Aucun budget pour AAAA — g pour dupliquer » au lieu du `grille?` actuel qui ne dessinait rien.

**Duplication.** `g` ouvre `EditionDuplication { pourcent: TextInput, pas: TextInput }` (préremplis
`0` et `0,01`), avec la cible `annee + 1` affichée. Entrée valide les deux `Decimal` (pas > 0),
vérifie que la cible n'a ni directives ni fichier, puis envoie
`Command::GenererAnnee { source: annee, cible: annee + 1, pourcent, pas }` ; Échap ferme sans envoi.
Le worker renvoie `LoadOutcome::EcritBudget` (et non `Ecrit`) pour ne pas sauter au Journal ;
`App` sélectionne alors `cible` comme année affichée, la grille venant du rechargement
(`donnees_fraiches`). Les refus (`Conflict`, `InvalidStep`, fichier existant) restent des erreurs
flashantes, sans écriture.

**Rollover.** `R` bascule `config.basculer_rollover(famille)` pour la famille de la ligne
sélectionnée (`tetes()`), puis affiche un flash. Le rendu reçoit la closure `rollover_actif` déjà
présente : les lignes dont la famille est active portent un `↻` en tête de ligne, et le pied de
l'écran affiche `Disponible <mois> : X` calculé par `rollover_de(...).disponible(mois)` pour le poste
sélectionné. Aucune écriture dans le ledger : la préférence vit dans `config.toml`.

**Handlers morts.** `traiter_action_saisie`, `traiter_action_journal`, `traiter_action_budget`,
`traiter_action_graphiques` et `traiter_action_git` sont supprimés : le routeur inline fait déjà le
travail ; seule la branche Budget est complétée (`GenererAnnee`, `BasculerRollover`).

## 2. Autocomplétion de la Saisie (M2)

Nouvel état `Completion { champ: ChampCompletion, index_posting: Option<usize>, candidats:
Vec<String>, selection: usize }` dans `UiState` :

- ouverture/recalcul à chaque frappe dans `Champ::Tiers` (`completer_payees`) et dans le sous-champ
  `Compte` d'un posting (`completer_comptes`, date du brouillon ou aujourd'hui, limite 8) ;
- fermeture si la saisie est vide ou sans candidat ;
- touches interceptées **avant** `TextInput::on_key` : ↑/↓ déplacent la sélection sans quitter le
  champ, Tab ou Entrée insèrent le candidat (remplacement complet, curseur en fin) et ferment,
  Échap ferme uniquement la liste (`Action::Aucun`, brouillon intact) ;
- sans liste, Tab garde son cycle de champs et Entrée son comportement actuels.

Rendu : overlay `Clear` + `List` ancré sous la ligne du champ, largeur `min(40, area.width - 2)`,
hauteur `candidats.len().min(6) + 2`, dessiné après le formulaire. `champ_actif` reste la seule
source du focus ; le popup n'en prend jamais.

## 3. Courbe du patrimoine (M3, extrait de M16)

`DashboardData.courbe` est déjà peuplée (`Vec<(String, Decimal)>`, étiquette `AAAA-MM`). Le tableau de
bord gagne un bloc `Length(6)` entre les jauges et le budget vs réel : titre
`Courbe du patrimoine — AAAA-MM → AAAA-MM`, valeur finale, et `Sparkline` normalisée entre le min et
le max de la série (jamais 0..max : un patrimoine élevé écraserait la variation), une barre par mois.
Premier et dernier mois affichés en texte sous la sparkline. Série vide → « Aucune donnée » ; un seul
point → valeur seule. Si `area.height < 34`, le bloc est masqué pour ne pas faire disparaître la table
budget (dégradation explicite, pas de clip silencieux).

`courbe_patrimoine` est corrigée : la fenêtre s'arrête au dernier mois transactionné et les 24 points
conservés sont les **derniers** du ledger (la boucle actuelle s'arrête après 48 mois puis garde les 24
derniers de cette fenêtre).

## 4. Écran Rapports (M15)

Layout : synthèse `Length(4)`, heatmap `Min(10)`, comparaison `Length(14)`, tableau mensuel `Min(6)`.

- **Heatmap** : lignes = catégories triées par total annuel décroissant, colonnes = 12 mois, cellule =
  un glyphe `" ░▒▓█"` selon le quartile du maximum de la matrice (0 → espace). En-têtes `Jan Fév Mar
  Avr Mai Juin Juil Aoû Sep Oct Nov Déc`. Titre avec l'année ; lignes en trop coupées par la hauteur
  disponible.
- **Comparaison N vs N−1** : table 12 lignes `Mois | N | N−1 | Écart | %`, pourcentage arrondi au
  point entier, écart signé ; `depenses_annee_precedente == None` → paragraphe « Aucune dépense en
  N−1 ».
- Les montants restent des `Decimal` ; seule la largeur des barres est convertie pour le dessin.
- « Jui » → « Juil » (aussi dans `views/budget.rs`).

## 5. Écran Git (M4)

- `rpa_git::FichierStatut` gagne `origine: Option<String>` (chemin source d'un renommage).
- `statut()` active `renames_head_to_index(true)` et `renames_index_to_workdir(true)` ; pour une
  entrée `Renomme`, `origine` vient de `head_to_index().old_file().path()` ou
  `index_to_workdir().old_file().path()` ; la liste est triée par chemin pour un rendu déterministe.
- `resume_diff()` appelle `diff.find_similar(None)` avant `stats()` : un renommage compte un fichier.
- Vue : nouvelle bande « Statut des fichiers » entre le résumé et le message (table `État | Fichier`,
  `Constraint::Percentage` pour le chemin, renommage `ancien → nouveau`), `UiState` gagne
  `selection` + `defilement`, ↑/↓ et Page↑/↓ bornés (le champ message ne consomme pas ces touches).
  Les conflits restent rappelés dans le résumé et bloquent le commit.

## 6. Journal (total général et boutons)

- **Total général = nombre de transactions**, pas une somme : chaque transaction a deux pattes et
  `LigneJournal.montant` est une valeur absolue. Ligne d'info :
  `"{filtrées} / {total} transaction(s) — {affichées} affichées, page x/y"` ; sans filtre actif,
  `"{total} transaction(s)…"` (pas de doublon).
- Barre d'action dans le bloc info (`Length(3)`), découpée en info `Min(0)` + `[ Modifier ]` +
  `[ Supprimer ]` ; zones poussées avant le retour anticipé « Aucune transaction », absentes si la
  page est vide. `[ Modifier ]` ouvre la Saisie en modification ; `[ Supprimer ]` appelle
  `confirmer_suppression(index_ledger)` (modale et empreinte existantes).
- Un clic sur une ligne **sélectionne** l'index du ledger visé (spec) au lieu d'ouvrir l'éditeur ; les
  zones des boutons sont ajoutées après celles des lignes, jamais chevauchantes.
- `Backspace` continue de supprimer (bug mineur hors périmètre) : le bouton n'élargit pas ce raccourci.

## 7. Tests

- `rpa-gui/tests/gui_tui.rs` : rendu de la courbe (3 points, vide), rapports (heatmap, N−1 absente,
  « Juil »), statut git (renommage, petit terminal), journal (totaux, boutons, zones), année
  budgétaire (état vide, sélection après duplication), autocomplétion (popup, Échap, insertion).
- `rpa-git/tests/lib.rs` : renommage indexé (`fs::rename` + `tout_indexer`) → une entrée `Renomme`
  avec `origine`, `resume_diff` à un fichier, cumul modifié + indexé (dette).
- `rpa-gui/src/viewmodel.rs` : courbe > 24 mois → 24 derniers points (scénario `Historique long`).
- Chaque scénario ajouté reçoit son marqueur `// spec: …` ; la dette régénérée ne peut que rétrécir.
