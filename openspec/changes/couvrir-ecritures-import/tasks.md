# Tasks — couvrir les écritures et l'import

## 1. Marquer l'existant

- [ ] 1.1 Inventorier les 13 scénarios et, pour chacun, vérifier qu'un test existant satisfait le THEN ; poser le marqueur `// spec:` au-dessus du test ou de son assertion ; vérifier `just verifier-specs` (les scénarios encore sans marqueur doivent être exactement ceux de la tâche 2).
- [ ] 1.2 Compléter un test existant plutôt que le marquer si ses assertions ne couvrent pas le THEN (notamment `reimport_decoche_les_doublons` pour la détection, et le mode édition) ; vérifier le test ciblé.

## 2. Ajouter les tests manquants

- [ ] 2.1 `garantir-integrite-ecritures/Pré-vérification sur copie scratch/Écriture introduisant une erreur` : test writer avec une transaction vers un compte fermé ; vérifier refus et ledger inchangé, marqueur posé.
- [ ] 2.2 `garantir-integrite-ecritures/Verrou d'écriture/Écritures concurrentes` : test déterministe avec verrou tenu puis écriture concurrente ; vérifier refus/attente sans corruption, marqueur posé.
- [ ] 2.3 `saisir-transaction/Ligne d'équilibrage explicite/Une ligne vide` et `Validation de forme/Ligne entièrement vide` : tests purs sur `Brouillon` (contrepartie explicite ; ligne sans compte ni montant ignorée), marqueurs posés.
- [ ] 2.4 `saisir-transaction/Mode édition/Enregistrer en édition` et `Refus conservant le brouillon/Compte fermé refusé par le writer` : tests `App` vérifiant la commande de modification et le brouillon conservé après refus, marqueurs posés.
- [ ] 2.5 `importer-releve/Détection des doublons/Réimport du même relevé` et les trois scénarios `Profil d'import par défaut configurable` : test de détection ou d'état d'import et test « aucun profil configuré », marqueurs posés.
- [ ] 2.6 Si un test révèle un comportement non conforme : s'arrêter, documenter l'écart et ouvrir un change de correctif ; ne pas modifier le comportement dans ce change.

## 3. Dette et documentation

- [ ] 3.1 Régénérer la dette avec `just verifier-specs-dette` ; vérifier 243 scénarios, 175 couverts, 68 en dette, puis `just verifier-specs` vert.
- [ ] 3.2 Mettre à jour les compteurs de `openspec/GAPS.md` (243/175/68) et vérifier que la liste de dette ne contient plus aucune des 13 entrées.

## 4. Vérification finale

- [ ] 4.1 Lancer `just check` et vérifier qu'il est vert.
- [ ] 4.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Faire relire le change avant implémentation.
- Archiver avec `openspec archive couvrir-ecritures-import` dans le dernier commit, puis `openspec validate --all --strict`.
