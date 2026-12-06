# Proposal

## Why

La revue complète de la 0.2.2 (2026-12-06) a montré que le lot 1 a sécurisé les écritures, mais que
**cinq fonctionnalités annoncées ne sont toujours pas atteignables** et que trois écrans n'affichent
pas ce que leurs specs exigent :

1. **Budget annuel figé** : la duplication d'année, la navigation d'année et la bascule du rollover
   existent côté worker, `rpa-budget` et config, mais aucune touche ne les déclenche. `g` est un
   placeholder vide, `etat.annee` n'est jamais réassigné, les handlers `GenererAnnee` /
   `BasculerRollover` sont sous `#[expect(dead_code)]`, et le disponible du rollover n'est jamais
   rendu (`_rollover_actif`). Le README et `piloter-budget` annoncent les trois.
2. **Autocomplétion de la saisie non branchée** : `completer_comptes` / `completer_payees` existent et
   sont testées, mais les paramètres de la vue Saisie sont ignorés (`_comptes`, `_payees`) et aucune
   liste n'est proposée. Le README promet « autocomplétion des comptes ouverts à la date et des tiers
   par fréquence ».
3. **Courbe du patrimoine jamais affichée** : la série est calculée et testée, le tableau de bord lui
   réserve une place dans son layout, mais seule la table budget vs réel est dessinée. Au passage, la
   fonction garde les 24 points d'une fenêtre de 48 mois au lieu des 24 derniers points du ledger, ce
   qui contredirait `Historique long` dès que la courbe serait visible.
4. **Écran Git sans statut par fichier** : `git.fichiers` ne sert qu'aux conflits, aucun tableau de
   statut, et libgit2 n'est jamais configuré pour détecter les renommages (`renames_head_to_index`,
   `renames_index_to_workdir` absents) : `EtatFichier::Renomme` est du code mort, un renommage sort en
   « supprimé » + « nouveau », et `resume_diff` le compte deux fois. `valider-et-versionner/Statut
   par fichier` et le README l'exigent.
5. **Rapports incomplets** : la heatmap catégories × mois et la comparaison N vs N−1 sont calculées
   puis jamais rendues ; l'écran n'a que la synthèse et le tableau mensuel, alors que
   `analyser-annee/Écran Rapports` exige cinq éléments.
6. **Journal** : le total général exigé par `parcourir-journal` n'est pas affiché, il n'y a pas de
   bouton de suppression (README), et un simple clic ouvre l'éditeur alors que la spec exige qu'il
   sélectionne la ligne cliquée.

Ces écarts ne sont pas détectés par `just check` : les scénarios correspondants sont en dette de
traçabilité (86 scénarios). Ce lot les branche et les couvre par des tests de rendu et de dépôt réel.

## What Changes

- **Année budgétaire** : `[` et `]` changent l'année affichée (années budgétées + année civile et
  année civile + 1, bornées) ; une année sans fichier affiche un état explicite, jamais un écran vide.
  `g` ouvre une modale de duplication vers N+1 (pourcentage d'ajustement et pas d'arrondi en
  `Decimal`), pré-vérifie le conflit, envoie `GenererAnnee` et laisse l'utilisateur sur l'année créée
  (l'outcome de génération ne bascule plus sur le Journal).
- **Rollover** : la touche `R` bascule la préférence de la famille de la ligne sélectionnée
  (config, sans écriture ledger) ; les lignes dont la famille est active portent une marque et le
  disponible cumulé du mois sélectionné est affiché. Les handlers morts sont supprimés.
- **Autocomplétion** : une liste de suggestions s'ouvre sous le champ Tiers et sous le compte d'un
  posting dès la frappe ; ↑↓ parcourent, Tab/Entrée insèrent (curseur en fin), Échap ferme sans
  annuler le brouillon ; la saisie d'un compte respecte la date du brouillon.
- **Courbe du patrimoine** : un bloc dédié du tableau de bord trace jusqu'à 24 points (derniers mois
  du ledger, min–max normalisé) avec le premier et le dernier mois en clair ; « Aucune donnée » si la
  série est vide ; masqué sur un terminal trop court. La sélection des 24 derniers points est
  corrigée.
- **Rapports** : layout à quatre blocs — synthèse, heatmap catégories × mois (glyphes par quartiles,
  catégories triées par total décroissant), comparaison N vs N−1 (mois, N, N−1, écart, pourcentage,
  message si N−1 absente) et tableau mensuel ; « Jui » corrigé en « Juil ».
- **Git** : `FichierStatut` gagne le chemin d'origine d'un renommage ; le statut active les deux
  détections de renommage et `resume_diff` déduplique ; l'écran affiche un tableau état / fichier
  (renommages `ancien → nouveau`), avec sélection et défilement bornés, conflits toujours bloquants.
- **Journal** : la ligne d'info indique le total filtré **et** le total général (nombre de
  transactions) ; une barre d'action propose `[ Modifier ]` et `[ Supprimer ]` sur la transaction
  sélectionnée, cette dernière réutilisant la modale de confirmation ; un clic sélectionne la ligne
  cliquée et n'ouvre plus l'éditeur.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `piloter-budget` : nouvelles exigences « Navigation entre les années budgétaires », « Duplication
  depuis l'écran Budget » et « Rollover affiché et basculable ».
- `saisir-transaction` : « Autocomplétion » décrit la liste de suggestions, son insertion et sa
  fermeture par Échap (l'exigence se limitait aux comptes ouverts et aux tiers par fréquence).
- `parcourir-journal` : « Liste des transactions » ajoute le total général ; « Modification par
  empreinte » et « Suppression avec confirmation » ajoutent les boutons de la barre d'action.
- `valider-et-versionner` : « Statut par fichier » ajoute le renommage (ancien et nouveau chemin) ;
  « Historique et résumé de diff » précise qu'un renommage compte un fichier.

`consulter-tableau-de-bord` et `analyser-annee` ne changent pas : leurs exigences décrivent déjà la
courbe et les cinq éléments de l'écran Rapports, que ce lot rend enfin vrais.

## Impact

- **Crates touchées** : `rpa-gui` (`app`, `views/budget`, `views/saisie`, `views/dashboard`,
  `views/rapports`, `views/git`, `views/journal`, `viewmodel`, `worker`), `rpa-git` (`statut`,
  `resume_diff`), `rpa-budget` (lecture seule, aucune écriture nouvelle).
- **Format ledger** : inchangé ; la duplication réutilise `write_year` (fichier d'année + include).
- **API publique** : `rpa_git::FichierStatut` gagne `origine: Option<String>` (constructeurs des tests
  à mettre à jour).
- **Comportement visible** : clic dans le journal = sélection (le README « double-clic pour modifier »
  reste faux jusqu'au lot 4, où il sera corrigé avec le reste de la documentation).
- **Données de la revue** : M1, M2, M3, M4, M15 et deux mineurs (total général, bouton de
  suppression) ; M5 et les autres points du lot 3 restent hors périmètre.

## Hors périmètre

M5 (devise perdue à l'édition), M10–M14, M16 (autres chiffres faux), M17, M18, M20, B4, les mineurs
non cités, le lot 3 et le lot 4 (documentation, GAPS, specs `naviguer-application` / `ouvrir-ledger`).
