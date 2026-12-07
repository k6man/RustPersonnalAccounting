# Tasks — couvrir la résolution du ledger et le versionnement

## 1. Marquer l'existant

- [x] 1.1 Inventorier les 31 scénarios et, pour chacun, chercher le test existant qui satisfait le THEN ; poser le marqueur `// spec: <capability>/<Requirement>/<Scenario>` au-dessus du test ou de l'assertion qui le porte.
- [x] 1.2 Compléter un test existant plutôt que le marquer si ses assertions ne couvrent pas le THEN ; vérifier le test ciblé.

## 2. ouvrir-ledger

- [x] 2.1 `Chaîne de résolution par priorité` (argument, `RPA_LEDGER`, variable vide, aucune configuration) : tests de `rpa_core::resolution` avec environnement contrôlé, sans toucher au vrai `~/.config`.
- [x] 2.2 `Pas de repli silencieux/Chemin configuré absent` : chemin inexistant rendu tel quel avec l'avertissement de résolution.
- [x] 2.3 `Détection du mode exemple/Argument pointant vers l'exemple` et `Surcharge de la configuration/Réglages désactivés` : `mode.est_exemple()` et `surcharge_config`.
- [x] 2.4 `Chargement complet et immuable` (erreur de validation, include manquant) : `Snapshot::load` produit un snapshot, `is_valid()` faux, erreur `E0001` consultable.
- [x] 2.5 `Directives sourcées/Directive synthétisée` : localisation d'une directive sans source → erreur explicite.
- [x] 2.6 `Soldes à une échelle de date` (début de journée, fin de ledger) : `StartOfDay` exclut le jour même, `EndOfDay` inclut la dernière journée.
- [x] 2.7 `Métadonnées de comptes/Plafond déclaré` : `ceiling: 22950.00 EUR` exposé.
- [x] 2.8 `Badge ledger d'exemple/Repli sur l'exemple` : rendu de l'en-tête en mode exemple.
- [x] 2.9 `Prise en charge du fichier allocations_epargnes.beancount` (include présent, absent) : chargement et exposition des `custom "allocation"`.
- [x] 2.10 `Worker unique et rechargement automatique` (modification externe, répertoire absent) : test du watcher avec debounce et démarrage sans panique quand le répertoire manque.
- [x] 2.11 `Bannière d'erreurs et échec de chargement` (échec au démarrage, au rechargement) : état conservé et message affiché, pas de spinner bloquant.

## 3. valider-et-versionner

- [x] 3.1 `Commit validé` (ledger invalide, identité absente, conflit non résolu, avertissements seuls) : tests `rpa-git` ; vérifier qu'aucun commit n'est créé sur refus.
- [x] 3.2 `Hook pre-commit` (commit invalide, avertissements seuls, hook partagé) : test du hook via le binaire ou le script, et `core.hooksPath` après `just setup-ledger` (dépôt scratch).
- [x] 3.3 `Message suggéré/Plusieurs mois` : plage `AAAA-MM → AAAA-MM`.
- [x] 3.4 `Statut par fichier/Fichier modifié et indexé` : états cumulés dans une seule entrée.
- [x] 3.5 `Historique et résumé de diff/Dépôt introuvable` : `disponible = false` sans erreur fatale.
- [x] 3.6 `Séparation des dépôts/Écran Git` : l'écran opère sur le dépôt du ledger résolu, jamais sur le dépôt logiciel.

## 4. Dette et documentation

- [x] 4.1 Régénérer la dette avec `just verifier-specs-dette` ; vérifier 248 scénarios, 211 couverts, 37 en dette, puis `just verifier-specs` vert.
- [x] 4.2 Mettre à jour les compteurs de `openspec/GAPS.md` et vérifier qu'aucune des 31 entrées ne subsiste dans la liste.

## 5. Vérification finale

- [x] 5.1 Lancer `just check` et vérifier qu'il est vert.
- [x] 5.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive couvrir-ledger-versionnement` dans le dernier commit, puis
  `openspec validate --all --strict`.
