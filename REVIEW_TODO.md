# REVIEW_TODO — Revue du code TUI `rpa-gui`

Date : 2027-01-01 — Branche : `develop`
Méthode : skill `ratatui` — lecture intégrale de `app.rs`, `main.rs`, `widgets/text_input.rs` ;
4 revues parallèles (vues A : dashboard/journal/budget/saisie/text_input ; vues B : import/git/
graphiques/rapports/épargne/configuration/aide ; worker + viewmodel + modules purs ; tests) ;
scripts du skill (`crate-versions.sh`, `lint-slop.sh`) ; reproduction du panic principal avec rustc.
Versions vérifiées : ratatui 0.26.3, crossterm 0.27.0 (épinglages cohérents avec
`ratatui-explorer =0.1.1`). `lint-slop` : 1 règle en échec (184 couleurs en dur dispersées).

Légende : 🔴 bloquant · 🟠 important · 🟡 mineur · ℹ️ info / dette de forme

---

## 🔴 Bloquants

| # | Emplacement | Constat |
|---|-------------|---------|
| B1 | `widgets/text_input.rs:173-181` (`move_backward`) | **Panic UTF-8** : flèche ← après un caractère multi-octets (`é`, `€`…) → `value[..cursor-1]` coupe en milieu de caractère → panic, crash de l'app. Reproduit : `end byte index 1 is not a char boundary; it is inside 'é'`. `delete_backward` (l.141-152) fait le walk correct ; copier ce pattern. **Aucun test ne couvre `move_backward`** (les tests Unicode ne testent que l'avant). ✅ **CORRIGÉ** : walk de frontière UTF-8 (pattern `delete_backward`) + test `text_input_fleche_gauche_recule_d_un_caractere_unicode`. |
| B2 | `app.rs:401-424` (`q_reste_a_l_ecran`) + contrôle `q` (~l.460) | **`q` quitte l'app en plein formulaire Configuration** : `Onglet::Configuration` tombe dans `_ => false` et le contrôle `q` est fait **avant** la délégation à `configuration.on_key`. Taper « q » dans le champ « Chemin du ledger » quitte l'app en perdant les edits non sauvegardés ; « ? » ouvre l'overlay au lieu d'être tapé. Correctif : `Some(Onglet::Configuration) => true` (ou au moins quand un champ a le focus). ✅ **CORRIGÉ** : `q` et `?` restent dans les champs texte du formulaire (champ Rollover exclu) + 2 tests de routage. |
| B3 | `views/import.rs:657-662` (`render`) | **I/O disque dans le chemin de dessin** : `if !etat.profils_charges { etat.charger_profils(main); }` lit `importers.toml` pendant `terminal.draw`. Violation de la convention « le worker fait TOUT le chargement ». Déplacer vers un `Command`/worker ou le niveau App. ✅ **CORRIGÉ** : chargement à l'entrée de l'onglet (`App::charger_profils_import`) ; `render()` ne fait plus aucune I/O (paramètre `main` retiré, 6 sites d'appel mis à jour). |
| B4 | `views/rapports.rs:33` | **Synthèse clippée** : `Constraint::Length(4)` → inner = 2 lignes pour 3-4 `ListItem` → « Épargne nette » et « Taux d'épargne » (exigés par la spec) ne sont jamais affichés. Il faut `Length(5)` minimum, 6 avec le taux. ✅ **CORRIGÉ** : zone dynamique 5/6 lignes selon la présence du taux + assertions de non-régression. |
| B5 | `views/rapports.rs:35` | **Ligne « Déc » clippée** : comparaison N vs N−1 en `Length(14)` ; il en faut 15 (2 bordures + 1 en-tête + 12 mois — `Table::layout` de ratatui 0.26 réserve 1 ligne d'en-tête, vérifié dans `table.rs`). « Déc » disparaît à chaque rendu. ✅ **CORRIGÉ** : `Length(15)` (12 mois + en-tête + 2 bordures) + assertion « Déc » dans le test de rendu. |

---

## 🟠 Importants

| # | Emplacement | Constat |
|---|-------------|---------|
| I1 | `views/dashboard.rs:358` (vs `:110`) | **État vide dans le mauvais chunk** : rend « Aucune donnée budgétaire pour ce mois. » dans `chunks[3]` au lieu de `chunks[index_budget]` (`4` si `avec_courbe`). Quand la courbe est visible, le message **écrase la sparkline** et la vraie zone budget reste vide. ✅ **CORRIGÉ** : rendu dans `chunks[index_budget]` + test `dashboard_etat_vide_budget_ne_mange_pas_la_courbe`. |
| I2 | `app.rs` `ui()` / `on_mouse()` (transverse) | **Souris : les overlays ne interceptent pas les clics** — les zones du contenu sont enregistrées avant celles des overlays et `on_mouse` prend le **premier** match : un clic sur un overlay (filtres, saisie, panneau Ledger, aide `?`) traverse et agit sur le contenu dessous (ex. `JournalModifier` derrière le panneau Ledger). Seules la modale de suppression et la confirmation budget interceptent. Correctif : intercepter la souris quand un overlay/modale est ouvert, ou itérer les zones en ordre inverse. ✅ **CORRIGÉ** : `zones_overlays_depuis` marque le début des zones d'overlay ; clics et molette bloqués sur le contenu quand un overlay/panneau est ouvert + test `souris_interceptee_quand_un_overlay_est_ouvert`. |
| I3 | `views/journal.rs:123-127`, `app.rs` (`on_key`, `on_mouse`), `filters.rs:77` | **Filtrage du ledger entier à chaque frame, calculé 3 fois** (vue, clavier, molette/clic), avec `to_lowercase()` par ligne par champ — amplifié par le redraw ~10 fps de `App::run` (`poll(100ms)`). Factoriser : calculer une fois et passer le résultat. |
| I4 | `views/budget.rs:662` (`arbre`) | **Reconstruction de l'arbre budgétaire à chaque frame** (`arbre()` + `somme_sous_arbre`, O(n²·profondeur) avec allocations) pour n'afficher qu'un nombre. À pré-calculer (viewmodel ou au changement d'état). Même principe : map `occurrences` (`budget.rs:435-438`). |
| I5 | `views/saisie.rs:788` | **Validation recalculée à chaque frame** (`residus()` + `erreurs()` : parse des montants à chaque rendu). Coût faible mais même pattern que I3/I4. |
| I6 | `app.rs:1222-1223`, `:1456` | **Clones inutiles dans le draw** : `comptes.clone()` / `payees.clone()` à chaque frame de l'overlay de saisie et de la Configuration, alors que `views/saisie.rs:606` ignore ces params (`_comptes`, `_payees`). ✅ **CORRIGÉ** : clones et params morts retirés (`saisie::afficher`, `configuration::afficher`, 8 sites d'appel mis à jour). |
| I7 | `views/import.rs:673` | **En-tête sous-dimensionné** : `Length(6)` (inner = 4 lignes) pour `render_entete` qui empile jusqu'à 5 lignes → la ligne « Options : [x] Détection doublons… » est clippée en cas nominal. Il faut `Length(7)`. ✅ **CORRIGÉ** : hauteur dynamique (3 lignes + profil + résolution + 2 bordures). |
| I8 | `views/import.rs:676-677` | **Bande avertissements et barre d'aide tronquées** : `Length(3)` → inner = 1 ligne pour erreur + plusieurs avertissements, et ~190 caractères de spans d'aide pour ~118 col disponibles à 120 col (Esc, `r`… invisibles). ✅ **CORRIGÉ** : bande messages dimensionnée sur le nombre de lignes (message + avertissements + bordures) ; barre d'aide à 4 lignes (2 intérieures, le `Wrap` existant fait le reste). |
| I9 | `views/import.rs:388-395` | **Annulation factice et message trompeur** : Esc pendant `en_chargement` pose `derniere_erreur = "import annulé"` puis `app.rs` exécute `reset_apres_ecriture()` qui **efface cette erreur** ; la commande worker n'est pas annulée — la preview arrivera quand même. |
| I10 | `views/rapports.rs` (fin de fichier) | **Aide mensongère + donnée inaccessible** : `raccourcis()` annonce `↑ / ↓ Défiler` mais il n'existe **aucun `on_key` pour Rapports** ni état de scroll ; la heatmap fait `take(lignes_visibles)` → catégories au-delà invisibles pour toujours. ✅ **Aide corrigée** : entrée « ↑ / ↓ Défiler » retirée (aucun binding). **Reste ouvert** : le défilement de la heatmap n'existe pas — nouveau comportement à spécifier via un change OpenSpec si souhaité. |
| I11 | `views/aide.rs:85-90` | **Off-by-one systématique** : `nb_lignes = groupes*2 + raccourcis + 4` ne compte pas la ligne vide après le titre → il manque 1 ligne et « ?: fermer cette aide » (l.135) est **clippée à chaque ouverture**. ✅ **CORRIGÉ** : `5` au lieu de `4` dans la formule + test de rendu `rendu_affiche_toutes_les_lignes_y_compris_le_pied`. |
| I12 | `views/saisie.rs:743-764` | **Postings sans défilement** : table rendue en non-stateful, sans offset — `↓` peut déplacer `posting_selectionne` au-delà de la hauteur visible → **sélection invisible** (Budget et Journal ont un `defilement`). |
| I13 | `worker.rs:996-1005` (`importer`) | **`rledger extract` sans timeout** + runtime tokio recréé à chaque commande : si le CLI hang, le thread worker est bloqué indéfiniment et l'UI reste en « en_chargement » (Esc ne retire pas la commande de la file). |
| I14 | `app.rs:735`, `:1074-1076` ; `config.rs:103-148` ; `views/import.rs:195,241` | **I/O sur le thread UI** (hors draw) : `RechargerProfils` (lecture fichier), `rfd::FileDialog::pick_file()` (dialogue natif bloquant), `Config::sauver()` (`create_dir_all` + write + **`file.sync_all()`** + rename, appelé par Ctrl+S et `basculer_rollover`), explorateur `ratatui-explorer` qui lit le FS à chaque touche de navigation. |
| I15 | `app.rs:254-270` (`run`) | **Redraw continu ~10 fps au repos** : `terminal.draw()` à chaque itération de la boucle, même sans événement — toute la reconstruction `ui()` (layouts, clones, zones, filtres I3) tourne en permanence. Ratatui ne diff que la sortie, mais le travail en amont est inutile au repos. |

---

## 🟡 Mineurs

### Routage clavier / souris

| # | Emplacement | Constat |
|---|-------------|---------|
| M1 | `app.rs:412` (`q_reste_a_l_ecran`, Journal) | Après `/`, `filtres_overlay=true` mais `champ_filtre_actif=None` jusqu'à la première touche → dans cette fenêtre, **`q` quitte l'application** au lieu d'entrer dans le filtre. |
| M2 | `views/journal.rs:422` | **`Backspace` = Supprimer** hors édition (`KeyCode::Delete \| KeyCode::Backspace`) : binding risqué (mémoire musculaire des champs texte). Préférer `Delete` seul. |
| M3 | `views/journal.rs:502-511`, `:528` | Overlay filtres : les lignes « Date »/« Montant » combinent 2 champs mais le clic n'active que `DateMin`/`MontantMin` — **bornes max inaccessibles à la souris** (Tab seulement) ; **pas de caret** pendant l'édition d'un champ. |
| M4 | `app.rs:1384` | Commentaire faux : « fermé par Échap ou clic hors zone », mais un clic hors zone ne matche aucune zone et ne fait rien ; le panneau Ledger ne se ferme que par Échap. |
| M5 | `views/epargne_allocations.rs:~430` | Ligne « ➕ Nouvelle enveloppe » inatteignable au clavier (`Down` borné à `enveloppes.len()`) mais atteignable à la souris — incohérence de modalité ; et un clic dessus **réinitialise la saisie en cours** (buffer perdu). |
| M6 | `views/configuration.rs:130-160` | `Champ::Rollover` est un **arrêt de focus sans interaction** : Tab/↑/↓ y arrivent, `rollover_selection` jamais utilisé, aucun toggle possible, aucun indicateur de focus visuel. |
| M7 | `app.rs:470` + AGENTS.md | AGENTS.md documente « Ctrl+1..9 **ou** F1..F9 » et le code ne gère que `KeyCode::F(n)`. Les commits récents (`4249ffc`) ont **voulu** retirer Ctrl+1..9 : c'est la doc AGENTS.md (et les libellés de la barre d'onglets « 1 Tableau de bord… ») qui est obsolète, pas le code. À synchroniser. ✅ **Doc AGENTS.md et commentaires corrigés**. **Reste** : les specs mentionnant Ctrl+1..9 → change OpenSpec à ouvrir. |

### Affichage / responsive

| # | Emplacement | Constat |
|---|-------------|---------|
| M8 | `app.rs` `zones_onglets` / `dessine_barre_ecrans` | Barre d'onglets ≈ **134 colonnes** pour 9 onglets : à 120 col, onglets 8-9 tronqués **et sans zone cliquable** (`break`). Seuls F8/F9/clavier restent. |
| M9 | `views/journal.rs:219-227` | Table du Journal en `Length` figés : 111 + spacing 6 + highlight 3 + bordures 2 = **122 > 120 col** (pitfall AGENTS.md) — préférer `Constraint::Percentage`. |
| M10 | `views/import.rs:950-958` | Largeurs figées `Length(5/12/2/12/13/6/8)` + `Min(20)/Min(30)` : passe juste à 120 col ; en dessous le solver sacrifie les `Length`. Préférer `Percentage`. |
| M11 | `views/rapports.rs:117-118` | Heatmap : `Percentage(26)` + 12 × `Percentage(6)` = **98 %** → reliquat vide en bout de ligne (`Flex::Start`). |
| M12 | `views/rapports.rs:89` | Troncture par `chars().count()` au lieu de `unicode-width` — incohérent avec `text_input.rs`. |
| M13 | `views/rapports.rs:53,150-152` | Conversions `f64` pour l'affichage (`try_into().unwrap_or(0.0)`) — convention « jamais f64 » (affichage seul). |
| M14 | `views/rapports.rs` (layout) | À petite hauteur, les `Min(10)`/`Min(6)` sont sacrifiés devant les `Length` → tableaux clippés silencieusement, pas de resize graceful avec scroll. |
| M15 | `views/import.rs:~870` | Montant affiché en Display brut `format!("{m} {d}")` au lieu de `crate::fmt::eur` → incohérence de formatage et clip probable dans `Length(13)`. |
| M16 | `views/graphiques.rs:201` | Barre `"█".repeat(pct as usize / 2)` jusqu'à 50 car. dans une colonne `Length(30)` → plafonnée : **100 % et 60 % indiscernables**. |
| M17 | `views/graphiques.rs:~228` | `format!("-{}", eur(depenses))` → « -- » si `depenses` négatif. |
| M18 | `views/graphiques.rs:~262` | `take(8)` sans indicateur de truncature. |
| M19 | `views/git.rs:~130-140` | Ligne de conflits non wrappeée : clippée horizontalement si beaucoup de fichiers en conflit. |
| M20 | `views/git.rs:~300-330` | Si `git.disponible == false`, la zone historique reste vide sans aucun message. |
| M21 | `views/epargne_allocations.rs:~118` | **Titre de bloc utilisé comme barre d'aide** (~118 car.) : anti-pattern, tronqué sous 120 col. |
| M22 | `views/epargne_allocations.rs:211-215,261-266` | **Pas de curseur visible en édition inline** : `edition_input.value` affiché brut au lieu de `ligne_avec_curseur()`. |
| M23 | `views/aide.rs:92` | Largeur fixe 60 sans wrap : descriptions longues clippées même sur terminal 120 col. |
| M24 | `views/saisie.rs:820,822` | Popup de completion : `48.min(area.width).max(16)` déborde si `area.width < 16` (`max(16)` après `min`) ; `y` peut passer **au-dessus de l'aire** si `hauteur > area.height` ; offset magique `+9` faux quand Tags/Liens repliés (hauteur 4↔6). |
| M25 | `views/saisie.rs:609` vs `:676-690` | Formulaire déplié : off-by-one cosmétique (hauteur 6 pour 5 lignes poussées → 1 ligne vide en bas). |
| M26 | `app.rs` `dessine_panneau_ledger` | Offsets magiques `zone.y + 5` / `+ 6` pour les boutons ; `zone.width - 4` peut sousflower sur terminal minuscule. |

### Zones cliquables (offsets magiques)

| # | Emplacement | Constat |
|---|-------------|---------|
| M27 | `views/journal.rs:254,261` (`height - 4`, `top() + 3`) ; `views/budget.rs:615,619-627` ; `views/saisie.rs:769-778` (`top() + 2`, `left() + 4`, `width - 8`) | Offsets corrects **aujourd'hui** vs ratatui 0.26.3 (bordure + en-tête + `bottom_margin(1)`) mais tout changement de structure du `Table` casse silencieusement le clic. Le pattern AGENTS.md (Rect capturé au rendu depuis la géométrie réelle) éviterait ça. |
| M28 | `views/saisie.rs:769` | Une ligne de posting à **compte vide** (nouvelle ligne) n'a **aucune zone cliquable** alors que le rendu affiche toutes les lignes. |
| M29 | Écrans Import, Configuration, Rapports | Aucune zone cliquable souris (contrairement à git/graphiques/épargne/journal) — incohérence transverse. |

### Couleurs / NO_COLOR / theme

| # | Emplacement | Constat |
|---|-------------|---------|
| M30 | transverse (184 occurrences, signalé par `lint-slop`) | **Couleurs en dur dispersées, aucun module `theme`, aucun repli monochrome**. Crossterm 0.27 honore `NO_COLOR` (vérifié dans les sources), mais l'app n'a aucune variante : onglet actif noir-sur-blanc indiscernable, flash d'erreur blanc-sur-rouge indistinguable, **sélection de la grille Budget** (`bg(DarkGray)` + cellule `bg(Blue)`, `budget.rs:258-263`) quasi invisible — seul `BOLD` survit. Le caret de `text_input.rs:114-117,124-127` (`fg(Black).bg(White)`) aussi. **Le Journal (`highlight_style(REVERSED)` + symbole `>> `) est le pattern de référence à généraliser.** Un `theme.rs` à rôles sémantiques (`couleur_erreur`, `couleur_selection`, `caret`) + variante monochrome est la dette la plus structnante. |

### Logique / données

| # | Emplacement | Constat |
|---|-------------|---------|
| M31 | `views/saisie.rs:284` (`vers_transaction`) | Si la ligne d'équilibrage a un résidu nul, le posting (dont le **compte a été saisi par l'utilisateur**) est **silencieusement omis** du fichier (`if !contrepartie.is_zero()`), sans avertissement. |
| M32 | `views/saisie.rs:381` (`parse_montant`) | `rsplit_once(' ')` rejette « 1 234,56 » (milliers à l'espace) alors que `filters.rs::montant_optionnel` l'accepte : **incohérence de parsing** entre saisie et filtres. Idem `epargne_allocations::parse_montant_saisi` refuse « 1.234,56 » (choix assumé, à documenter). |
| M33 | `fmt.rs:46-51` (`pourcent`) | `f64` dans une signature publique (convention Decimal) et `.abs()` qui **perd le signe** d'un pourcentage négatif. |
| M34 | `viewmodel.rs:384` (`cascade`) | `balances_at(...).unwrap_or_default()` **avale l'erreur** : en cas d'échec, `variation_patrimoine` est affichée par rapport à 0, silencieusement fausse sur un écran financier. |
| M35 | `viewmodel.rs:843` (`courbe_patrimoine`) | Suppose les entrées **triées par date** (`Directive::Transaction(_) => break`) : une transaction hors ordre dans le fichier est appliquée en retard → courbe fausse. Hypothèse non garantie. |
| M36 | `viewmodel.rs:482-490` | `build_with_allocations` prétend « éviter un recalcul » mais `build()` recalcule `build_allocations_view` avant d'être remplacé : double calcul + doc inexacte. |
| M37 | `views/budget.rs:937-940` | PageDown utilise `etat.visibles` **brut** (pas `.max(1)` comme `defiler`) : à `visibles == 0` (terminal minuscule), la sélection peut **reculer** au lieu d'avancer. |
| M38 | `views/budget.rs:757` | `d.date.to_string().starts_with(&format!("{cible}-"))` : test d'année par chaîne ; `d.date.year() == cible` serait plus clair et équivalent. |
| M39 | `views/saisie.rs:250` | La vue appelle `crate::worker::aujourd_hui()` alors que `viewmodel::build` injecte la date « pour la testabilité » : layering à inverser (date injectée dans `UiState`). |
| M40 | `config.rs:161` (`basculer_rollover`) | Mute en mémoire puis sauve : si la sauvegarde échoue, l'état affiché diffère du fichier persisté. |
| M41 | `config.rs::chemin()` | `$HOME/.config` en dur, ignore `XDG_CONFIG_HOME` sous Linux. `Config::charger()` appelé deux fois au démarrage (`main.rs:96` + `App::new`). |
| M42 | `filters.rs:157-158` | `Pagination::pages` divise par `par_page` (champ `pub`) : panic si `par_page == 0` ; en pratique toujours 100, aucun risque actuel. |
| M43 | `worker.rs:~1010-1040` | Parsing en dur de chaînes **anglaises** de la sortie CLI `rledger` (`extraire_nb_doublons_filtres`, `extraire_ml_suggestions`) : fragile au changement de formulation, échec silencieux. |
| M44 | `worker.rs:1495` (`est_doublon`) | O(n×m) ; OK pour des relevés typiques, à surveiller sur gros fichiers. |
| M45 | `viewmodel.rs:449` et suivants | Noms de comptes en dur (`Assets:Banque:CompteCourant`, `Assets:Epargne:LivretA/LDD`) : l'UI est liée à un plan de comptes unique ; un ledger au plan différent affiche des zéros silencieux. Convention du foyer assumée. |

### Code mort / doc / divers

| # | Emplacement | Constat |
|---|-------------|---------|
| M46 | `views/git.rs:380` vs `:354-368` | **Aide mensongère** : `raccourcis()` annonce `c` « Commit (bouton) » mais `on_key` n'a **aucune branche `Char('c')`** ; le raccourci `t` (champ précédent) n'apparaît pas dans l'aide. ✅ **CORRIGÉ** : aide alignée sur `on_key` (Tab/t, Entrée, r ; entrée « c » retirée). |
| M47 | `views/graphiques.rs:365` vs `on_key` | **Aide mensongère** : annonce `Tab` « Basculer la répartition » mais le binding est `'t'`. ✅ **CORRIGÉ** : aide alignée (`t`, ajout de `1 / 2 / 3`). |
| M48 | `views/graphiques.rs` `on_key` + `app.rs` (~l.553) | `on_key` retourne `None` dans **toutes** les branches → `ActionGraphiques::ChangerOnglet/BasculeRepartition` jamais construits et le `match` correspondant dans `app.rs` est du **code mort** (mutation directe + `Option` jamais `Some`). ✅ **CORRIGÉ** : `on_key` retourne `bool`, enum `ActionGraphiques` et `match` mort dans `app.rs` supprimés. |
| M49 | `views/git.rs` `afficher()` | Retourne `Option<ActionGit>` toujours `None` — signature morte. ✅ **CORRIGÉ** : `afficher()` ne retourne plus rien. |
| M50 | `views/import.rs` `raccourcis()` | Incomplet vs `on_key` (manquent f, d, m, e, c, a, Espace…). ✅ **CORRIGÉ** : liste complète alignée sur `on_key` (j/k, PgUp/PgDn, h/l, Espace, a, e, c, Entrée, f, d, m, r). |
| M51 | `views/import.rs:909-917` + `:~975` | Sélection **doublement stylée** : cellules pre-stylées `bg(Blue)` **et** `highlight_style` identique passé à la Table — redondant. |
| M52 | `views/graphiques.rs` `UiState` | `annee`/`mois` inutilisés (état mort) ; `parts_pourcent` recalculé à chaque frame (négligeable). |
| M53 | `views/aide.rs:105,138` | Titre dupliqué : ligne de contenu « Raccourcis — X » + titre de bloc « Aide — X ». |
| M54 | `main.rs:9` + AGENTS.md | Doc `COMPTA_ECRAN` liste « saisie », qui n'est plus une valeur valide (`Onglet::depuis_env` n'a pas d'alias) → repli silencieux sur le dashboard. ✅ **Doc corrigée** (`main.rs`, AGENTS.md). **Reste** : les specs `naviguer-application` et `afficher-aide-raccourcis` mentionnent encore Ctrl+1..9 → synchronisation via un change OpenSpec (jamais d'édition manuelle de `openspec/specs/`). |
| M55 | `worker.rs:156-158` | Doc de `Command::GitCommit` décrit `message = Some/None` (Option) alors que la variante porte `message: String` : doc obsolète. |
| M56 | `widgets/text_input.rs:154-164` | `delete_forward` alambiqué : `char_indices().next()` renvoie toujours `(0, c)`, donc `end = cursor` toujours ; `self.value.remove(self.cursor);` seul suffirait. |
| M57 | `widgets/text_input.rs` `ligne_avec_curseur` | Ne tronque jamais (`max_width` ignoré ici) : une valeur plus longue que l'aire clippe et **le curseur sort visuellement de l'écran** — pas de scroll horizontal (limite connue, à assumer ou traiter). |
| M58 | `views/dashboard.rs:136,154` | `EtatJauge::fraction(&EtatJauge::Ok, ...)` passe un `self` factice (la méthode ignore `self`) puis `(fraction * 100.0) as u32` : calcul `f64` + cast `as` dans la vue. Troncature `{:<22}`/`{:>10}` = chars, pas colonnes (casse avec noms de comptes larges). |
| M59 | `views/saisie.rs:606` | Params `_comptes`/`_payees` de `afficher` inutilisés (completion calculée dans `on_key`) : params morts à retirer. ✅ **CORRIGÉ** (voir I6). |
| M60 | `views/saisie.rs` (Enter sur Postings) | `Enter` envoie même avec des erreurs de forme visibles ; le « ✓ prête à enregistrer » de la bande « Avis » n'est pas une condition d'envoi (le writer refuse ensuite — UX acceptable mais à assumer). |
| M61 | `app.rs` `zones_onglets` | Suppose les libellés ASCII (« nombre de caractères = largeur d'affichage ») : correct pour « Épargne / Allocations » (É = largeur 1), fragile si un libellé large apparaît. |
| M62 | `worker.rs:533` (`localiser`) | `Some(p.as_str().to_string()) == empreinte.tiers` alloue une `String` par comparaison dans la recherche linéaire (thread worker, acceptable). |

---

## 🧪 Tests

| # | Emplacement | Constat |
|---|-------------|---------|
| T1 | `tests/gui_tui.rs:395-410` (`journal_render_ne_panique_pas`) ; `:720-740` (`saisie_render_ne_panique_pas`, `saisie_rendu_edition_posting_ne_panique_pas`) | **Tests de rendu sans assertion sur le buffer** : se vérifient « ne panique pas », ne couvrent aucun état visible. Le second simule une édition sans vérifier que le champ est rendu avec le caret. |
| T2 | `tests/gui_tui.rs:4060-4075` (`clic_apres_defilement`) | **Test vide** : crée un `TestBackend`, ne dessine rien, aucune assertion — un stub. |
| T3 | `tests/gui_tui.rs:4050-4058` (`hints_clavier_presents`) | Rend le journal mais ne vérifie pas la présence des hints clavier. |
| T4 | `tests/gui_tui.rs:1879-1950` (`epargne_allocations_render`) | Assertions sur des montants bruts (`"30069.48"`) sans formatage européen (`30 069,48 €`) : ne vérifie pas le format d'affichage réel. |
| T5 | `tests/gui_tui.rs:3700-3730`, `:3820-3840` | Assertions en **OU** au lieu de ET (`contains("Raccourcis") \|\| contains("Aide")`, `contains("Ctrl+E") \|\| !contains("Tags")`) : le test passerait pour la mauvaise raison. |
| T6 | `tests/import_gui.rs:185-210` (`selection_affichee_suit_le_defilement`) | Assertions sur des **coordonnées exactes** du buffer (`tampon.get(2, 10).bg == Color::Blue`) : fragile, casse sans indication claire si la mise en page change. ✅ **CORRIGÉ** : le test localise les lignes par leur contenu (« LIGNE 05 »/« LIGNE 08 ») au lieu de coordonnées figées. |
| T7 | `tests/watcher.rs:15-45`, `:50-80` | **Tests temporels fragiles** : `sleep(500ms)` pour laisser l'observation s'installer (pas de retry), `recv_timeout(700ms)` pour l'absence d'événement. Sur machine chargée, peuvent être flaky. |
| T8 | `tests/budget_gui.rs:30-50` (`donnees()`) | Si le ledger d'exemple est absent, le test fait `return` silencieusement au lieu de `panic!` : en CI, une absence de fixture serait masquée. |
| T9 | transverse | Aucun des 7 fichiers de `views/` B n'a de test de rendu `TestBackend` malgré la convention AGENTS.md ; les tests `aide.rs` sont uniquement unitaires sur les structures. |
| T10 | coverage | **Aucun test ne couvre `move_backward`** (voir B1) — les tests Unicode de `text_input` ne couvrent que `move_forward` et la troncature. |

**Points forts des tests (à préserver)** : fixtures avec lignes réelles, helpers `render_safe`/`texte_rendu`, messages d'assertion avec `{texte:?}`, tests de régression Unicode (`Café`, `aébc`), tests responsive (80 col, 80×6), tests d'états vides explicites, `e2e_saisie.rs` de bout en bout via scratch, tests de cohérence clic/rendu des onglets (`onglets_zones_largeurs_reelles`, `clic_sur_un_onglet_du_rendu_change_d_ecran`), traçabilité spec → test par marqueurs `// spec:`.

---

## ✅ Points forts du code (constatés)

- Architecture worker/mpsc saine **pour le ledger** : `Snapshot::load`, writers, git, import passent par le thread worker ; `App::run` ne fait que draw → `try_recv` → `poll`.
- Routage clavier par priorité correct et **très bien testé** (Ctrl+C > modale > aide > F1..F9 > overlay > écran > global).
- `KeyEventKind::Press` filtré globalement (`touche_appuyee`) — testé Press/Release/Repeat.
- `zones_cliquables: Vec<(Rect, ActionClique)>` : pas de coordonnées magiques **en principe**, arithmétique partagée entre rendu et zones + test de cohérence.
- `rect_centre` borné à l'aire ; modales via `Clear`.
- États vides/chargement/erreur explicites partout (« Aucune transaction… », « Aucun budget pour AAAA… », badge ledger d'exemple).
- Montants en `Decimal` de bout en bout ; `f64` réservé au tracé (conforme).
- `main.rs` : garde `Drop` + hook panic de restauration du terminal, testés.
- Grille Budget en `Constraint::Percentage` (conforme au pitfall AGENTS.md).
- Sélection du Journal en `REVERSED` + `>> ` : survit à NO_COLOR (pattern de référence).

---

## 🎯 Ordre de traitement suggéré

1. **B1** ✅ **fait** — corriger `move_backward` (pattern de `delete_backward`) + test de non-régression « é » + ←
2. **B2** ✅ **fait** — `q_reste_a_l_ecran` : couvrir `Onglet::Configuration`
3. **B3** ✅ **fait** — sortir `charger_profils` du draw (worker ou App)
4. **B4/B5** ✅ **fait** — recalibrer les `Length` de Rapports (5/15)
5. **I1** ✅ **fait** — dashboard : `chunks[index_budget]` dans l'état vide
6. **I2** ✅ **fait** — intercepter la souris quand un overlay/modale est ouvert
7. **I6** ✅ **fait** (clones/params morts) — **I3/I4/I5/I15** restent : sortir les recalculs du draw (filtrage journal factorisé, `arbre()`, validation, redraw)
8. **I11** ✅ **fait** — off-by-one `aide.rs` (+1 ligne)
9. **I7/I8** ✅ **fait** — recalibrer les `Length` d'Import (7, avertissements, aide)
10. **M46/M47/M48/M49/M50** ✅ **fait** — aligner chaque `raccourcis()` sur le `on_key` réel + signatures mortes (I10 : aide corrigée, défilement heatmap à spécifier)
11. **M30** — créer `theme.rs` avec variante monochrome (REVERSED/BOLD)
12. **M8/M9/M10** — responsive : barre d'onglets, Tables en `Percentage`
13. **T1-T3/T10** — renforcer les tests de rendu « ne panique pas » avec des assertions sur le contenu visible
14. **M54/M7** ✅ **doc fait** — reste : change OpenSpec pour synchroniser les specs (Ctrl+1..9 encore mentionné)
