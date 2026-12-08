# GAPS — écarts connus entre specs, code et documentation

Un écart listé ici est à traiter (change OpenSpec ou correctif), pas à ignorer.
Mis à jour le 2026-12-08.

## Ouverts

Aucun écart connu. La traçabilité spec → test est complète (250 scénarios, 250 marqueurs) et
`just check` la vérifie à chaque commit : la liste de dette est close, `verifier-specs` refuse toute
entrée dans `openspec/specs-tests-non-couverts.txt`, qui ne garde que son en-tête.

## Historique

- **2026-12-08 — marqueur attaché à un test réel, CI alignée** : `verifier-specs` ne compte plus un
  marqueur posé devant une fonction ordinaire, un `mod`, un test `#[ignore]` ou un test désactivé
  par `#[cfg(any())]` — les 277 marqueurs existants (250 clés) restent valides ; la CI exécute
  `just check` dans un seul job au lieu d'en recopier les recettes ; `githooks/pre-commit` lance
  `verifier-specs` et `test-scripts` dès que `crates/`, `openspec/` ou `scripts/` bougent
  (`durcir-tracabilite-et-ci`).
- **2026-12-08 — liste de dette close** : la dette étant à zéro, `verifier-specs` refuse désormais
  toute entrée dans `openspec/specs-tests-non-couverts.txt` (le fichier est figé à son en-tête), le
  mode `--ecrire-dette` et la recette `verifier-specs-dette` disparaissent : la seule sortie est de
  poser le marqueur `// spec: …`. Un scénario sans test et une entrée de dette échouent séparément,
  avec leur propre message.
- **2026-12-08 — dette de traçabilité soldée** : les 2 derniers scénarios de `regler-application`
  sont tracés. Le test de bascule relit désormais le TOML écrit (la famille figure sous
  `[rollover]`, pas seulement en mémoire) et le test de TOML corrompu distingue fichier absent
  (défauts, sans diagnostic), TOML invalide et chemin illisible non-TOML (un dossier) : les deux
  branches d'erreur posent `corrompu`, le drapeau que l'application convertit en bandeau. Dette :
  250 couverts, 0 sans marqueur (`couvrir-regler-application`).

- **2026-12-07 — parcours Tableau de bord couvert** : les 5 scénarios de
  `consulter-tableau-de-bord` sont tracés (marqueurs sur les soldes de fin de ledger, le tri des
  dépassements et les états de jauge, avec les bornes exactes à 90 % et 100 %). Deux trous réels
  comblés : `EtatJauge::fraction` plafonne à 1 (vérifié aussi au rendu : une jauge à 130 % affiche
  100 %), et le patrimoine net ignore l'Equity d'ouverture sur un ledger synthétique (1 000 €
  d'actifs contre −1 000 € d'Equity → 1 000, pas 0). Dette : 248 couverts, 2 sans marqueur
  (`couvrir-consulter-tableau-de-bord`).
- **2026-12-07 — parcours Analyse de l'année couvert** : les 6 scénarios de `analyser-annee` sont
  tracés (marqueur sur la comparaison N−1 ; tests nouveaux pour le découpage d'un compte à un seul
  segment, la cascade sans double compte des intérêts sur un ledger synthétique, l'agrégat « Autres »
  au-delà de huit catégories, l'ordre identique des postes budget vs réel sur les deux écrans, et les
  mini-onglets pilotés au clavier puis vérifiés au rendu). Dette : 243 couverts, 7 sans marqueur
  (`couvrir-analyser-annee`).
- **2026-12-07 — parcours Navigation couvert** : les 7 scénarios de `naviguer-application` sont
  tracés (marqueurs sur F4 → Budget, Esc depuis le Journal, succès et erreur du flash ; tests
  nouveaux pour le filtre Press/Release — predicate `touche_appuyee` extraite de `App::run` —, le
  clic réel sur une zone d'onglet enregistrée au rendu et `COMPTA_ECRAN` via `Onglet::depuis_env`).
  L'erreur du flash est désormais testée jusqu'au remplacement par le message suivant, puis à son
  expiration. Dette : 237 couverts, 13 sans marqueur (`couvrir-naviguer-application`).
- **2026-12-07 — parcours Budget couvert** : les 10 scénarios de `piloter-budget` sont tracés
  (marqueurs sur le prorata mi-mois, le round-trip à valeur égale, le commentaire non adjacent et le
  rollover en dépassement ; tests nouveaux pour le mois invalide, le poste sans directive, le réel
  avant début d'effet, le mois sous le budget, le commentaire multi-lignes et le budget d'épargne
  avec intérêts). Dette : 230 couverts, 20 sans marqueur (`couvrir-piloter-budget`).
- **2026-12-07 — parcours Journal couvert, molette bornée à la page** : les 7 scénarios de
  `parcourir-journal` sont tracés (marqueurs sur molette, Page↑↓ et empreinte introuvable ; tests
  nouveaux pour 50/100 transactions, annulation de la suppression, recalage de page après filtre et
  directives avant les transactions). L'audit a montré que la molette bornait la sélection au total
  filtré au lieu de la page affichée : elle suit désormais la taille de page, comme les flèches.
  Dette : 220 couverts, 30 sans marqueur (`couvrir-parcourir-journal`).
- **2026-12-07 — `Directive synthétisée` tranché** : le scénario promettait une erreur de localisation
  pour une directive sans source qu'aucun code ne produit — `rustledger` synthétise ses pads en
  interne sans les exposer, et le `Snapshot` ne connaît que les entrées du parseur, toutes localisées.
  Décision : retirer le cas plutôt que fabriquer des directives qu'aucune écriture ne pourrait viser.
  `Localisation des directives` (qui remplace `Directives sourcées`) spécifie à la place l'erreur
  réellement atteignable : un index périmé rend `CoreError::NoSource` et aucun fichier n'est modifié,
  testé dans `ouvrir_ledger.rs`. Dette : 213 couverts, 37 sans marqueur
  (`arbitrer-directive-synthetisee`).
- **2026-12-07 — marqueurs de traçabilité audités** : relecture à froid des marqueurs du commit
  `6330682` — un marqueur faux retiré (`Directive synthétisée`), un test rendu significatif (le
  ledger de validation avait des postings non indentés : il testait un parse cassé, pas une assertion
  fausse), soldes de début et de fin de journée enfin distingués, chemin configuré absent comparé
  exactement, include allocations testé sur un ledger scratch, débounce du worker vérifié sur une
  rafale, panneau du ledger imposé sans bouton de choix. Dette : 212 couverts, 38 sans marqueur.
- **2026-12-07 — résolution et versionnement couverts, doublons par FITID** : les 31 scénarios de
  `ouvrir-ledger` et `valider-et-versionner` sont tracés (marqueurs sur les tests existants,
  `ouvrir_ledger.rs`, `hook_pre_commit.rs`, `versionnement.rs` ajoutés) ; la dette passe de 68 à 37.
  L'import tranche désormais par le lien `^ofx-…` : un FITID déjà présent marque le doublon même si la
  banque a réécrit le libellé, deux FITID distincts ne le sont jamais (`fiabiliser-doublons-fitid`).
- **2026-12-07 — métadonnées et commentaires de posting conservés** : `PostingVue` et
  `PostingOrigine` transportent les métadonnées et les commentaires du posting, rejoués à l'identique
  tant que le compte et le texte du montant n'ont pas bougé ; la réécriture d'une transaction annotée
  ne perd plus ses notes. Le parseur d'extraction n'invente plus de posting à partir d'un commentaire
  ou d'une métadonnée. Restent hors périmètre, signalés : le flag de posting (`!`) et les
  commentaires de transaction hors postings.
- **2026-12-07 — FITID OFX conservés** : la décision est de garder l'identifiant fourni par la
  banque. `parser_ligne_entete` lit les liens `^…` de l'en-tête d'extraction (hors chaînes entre
  guillemets) et les porte jusqu'au ledger écrit ; `import_gui` teste le parseur et le brouillon,
  `import_reel` vérifie les FITID des trois profils OFX dans le fichier mensuel. La tâche 3.3 de
  `eprouver-import-reel` devient vraie sans amendement.
- **2026-12-07 — harnais E2E durci** : `import_reel` échoue si `rledger` manque en CI, exige
  explicitement la version `0.25.0` et vérifie que `charger_importers_pour_ledger` résout
  l'`importers.toml` du scratch.
- **2026-12-07 — import réel éprouvé** : les neuf profils livrés importent leurs fixtures CSV/OFX,
  écrivent dans un ledger scratch, rechargent les soldes et marquent les doublons au réimport. Le
  correctif `ouvrir-replis-ofx` ouvre `Expenses:Unknown` / `Income:Unknown`. L'E2E a aussi révélé
  que `Command::Importer` lançait `rledger` hors du runtime Tokio ; corrigé dans le worker avec le
  test de non-régression `import_reel`.
- **2026-12-07 — import livré débloqué** : les neuf profils ont des replis explicites vers
  `Expenses:Divers` / `Income:Autres`, les 27 comptes techniques du dictionnaire marchand `rledger`
  0.25 sont ouverts, et un test d'extraction prouve les deux chemins. `eprouver-import-reel` peut
  reprendre.
- **2026-12-07 — écritures et import couverts** : les 13 scénarios critiques d'écriture et d'import
  sont tracés (8 tests existants marqués, 5 tests ajoutés) ; la dette passe de 81 à 68.
- **2026-12-07 — documentation alignée sur le code réel** (lot 4) : `naviguer-application` décrit
  les neuf écrans et Ctrl+1..9 / F1..F9 (specs et barre d'aide), `ouvrir-ledger` décrit l'include
  manquant comme un ledger invalide (`E0001`, `rpa check` sort en 1) et ne promet plus de span
  d'octets, `regler-application` documente `profil_import_defaut`, `piloter-budget` ne promet plus
  de note sur les intérêts. README (journal, budget d'épargne) et doc de `COMPTA_ECRAN` corrigés.
- **2026-12-06 — fonctions annoncées branchées** (lot 2) : courbe du patrimoine au tableau de
  bord, quatre blocs de rapports, renommages et défilement dans Git, totaux et boutons
  Modifier/Supprimer au journal, navigation d'année, duplication et rollover au budget,
  autocomplétion de la saisie.

- **2026-12-04 — écriture dans une année non incluse** : `main.beancount` inclut les transactions
  **par année** (`transactions/AAAA/*.beancount`). Une écriture datée d'une année non incluse
  (premier import de janvier d'une nouvelle année) créait un fichier que le loader ne lisait pas :
  elle était annoncée réussie, mais ni validée ni visible. Le change `inclure-annee-transactions`
  ajoute l'include de l'année dans la même mutation atomique que le fichier mensuel ; un fichier
  inchangé n'est plus réécrit.
- **2026-12-04 — brouillon d'import corrigeable au libellé seulement** : la spec annonce des
  brouillons « à accepter, corriger ou ignorer », l'écran ne corrigeait que le libellé ; le compte
  de contrepartie (la catégorie) partait tel quel au ledger. Le change `corriger-compte-import`
  ajoute la touche `c` et la colonne « Contrepartie ».
- **2026-12-04 — traçabilité non vérifiable mécaniquement** : ajout de `just verifier-specs`
  (`scripts/verifier_specs.py`), de la liste de dette `openspec/specs-tests-non-couverts.txt` et
  du contrôle dans `just check`.

- **2026-12-04 — écriture d'import non atomique** : `importer_ecrire` écrivait le relevé ligne par
  ligne ; une ligne refusée laissait les précédentes sur disque, alors que le ledger doit rester
  inchangé (`garantir-integrite-ecritures`, `importer-releve`). `append_transactions` ajoute le lot
  en une seule mutation (verrou, pré-vérification scratch, écritures atomiques, revalidation).
- **2026-12-04 — brouillons d'import non modifiables** : la spec annonçait des lignes à « accepter,
  corriger ou ignorer », l'écran écrivait tout le preview. Espace exclut la ligne sélectionnée,
  `e` corrige son libellé, `a` bascule tout ; une preview vidée par une écriture ne peut plus être
  réécrite par un second Entrée.

- **2026-12-04 — saisie d'enveloppe sans effet** : sur un ledger dont `main.beancount` n'incluait
  pas `allocations_epargnes.beancount`, `write_allocation` écrivait la ligne mais le rechargement ne
  la lisait pas. L'include est désormais ajouté dans la même mutation atomique ; comportements
  tracés par le change `allocation-saisie-effective`.
- **2026-12-04 — montant saisi invisible** : la ligne d'édition d'une nouvelle enveloppe n'était
  rendue que tant que le nom était vide et disparaissait en phase montant (écriture correcte, aucun
  retour visuel). Rendue pendant les deux phases, test de rendu `epargne_allocations_new_montant_affiche`.
- **2026-12-04 — préremplissage concaténé** : le champ d'édition prérempli recevait la frappe en
  plus de l'ancienne valeur (« 1200 » + « 3000 ») ; la première frappe remplace désormais la valeur.

- **2026-12-04 — raccourci d'onglet** : `proposal.md`, `design.md` et la tâche 6.3 du change
  annonçaient Ctrl+8 / F8 ; l'application a neuf onglets (Ctrl+9 / F9). Delta de spec, README,
  proposal, design et tâches alignés sur le code.
- **2026-12-04 — include introuvable** : le delta `ouvrir-ledger` annonçait un échec fatal du
  chargement quand l'include `allocations_epargnes.beancount` est déclaré sans fichier. Rustledger
  renvoie en fait un ledger chargé mais invalide (erreur « not found ») : spec corrigée, test ajouté.
- **2026-12-04 — `parse_allocations`** : le montant était lu à l'index 2 des valeurs `custom`
  au lieu de 1 (rustledger 0.24), donc aucune directive n'était lue et les tests de parsing ne
  testaient rien. Corrigé, tests rendus significatifs.
- **2026-12-04 — suppression d'enveloppe** : la tâche 7.5 et le delta `consulter-tableau-de-bord`
  exigeaient une modale de confirmation, le code supprimait directement. Modale généralisée
  (transactions + enveloppes), test ajouté.
- **2026-12-04 — tests annoncés mais absents** : les tâches 7.2→7.6 et 8.1→8.3 citaient des tests
  `gui_tui` inexistants ; ils sont écrits (rendu, édition, création, suppression, clic, intégration,
  persistance, CRUD).
- **2026-12-04 — écritures du même jour** : à date égale, la première valeur gagnait (`>` sur
  `(date, nom)`), donc un montant zéro saisi le jour même restait sans effet. Corrigé (`>=`).
- **2026-12-04 — fins de fichier** : chaque écriture laissait des lignes vides en fin de
  `allocations_epargnes.beancount` ; contenu normalisé par le writer.
