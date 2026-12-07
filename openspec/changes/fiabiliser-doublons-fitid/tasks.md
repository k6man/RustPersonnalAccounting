# Tasks — reconnaître un doublon d'import par son FITID

## 1. Détection

- [ ] 1.1 Extraire des transactions existantes l'ensemble des liens `ofx-…` (toutes transactions du snapshot), en plus de la clé actuelle.
- [ ] 1.2 Dans `est_doublon` : si le brouillon porte un lien `ofx-…`, répondre uniquement sur sa présence dans cet ensemble ; sinon garder la comparaison date + compte + montant + devise + libellé.
- [ ] 1.3 Écrire les tests unitaires : FITID connu avec libellé différent → doublon ; deux brouillons jumeaux à FITID distincts, absents du ledger → aucun doublon ; brouillon sans FITID → comportement inchangé.

## 2. Traçabilité

- [ ] 2.1 Poser le marqueur `// spec: importer-releve/Détection des doublons/Libellé réécrit par la banque` et `…/Deux achats identiques avec des FITID distincts` sur les tests correspondants.
- [ ] 2.2 Vérifier que `Reimport du même relevé` et `Deux achats identiques le même jour` restent couverts après le changement de règle.

## 3. Vérification finale

- [ ] 3.1 Lancer `just check` et vérifier qu'il est vert.
- [ ] 3.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive fiabiliser-doublons-fitid` dans le dernier commit, puis
  `openspec validate --all --strict`.
