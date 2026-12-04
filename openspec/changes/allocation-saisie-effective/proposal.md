# Proposal

## Why

La saisie d'une enveloppe dans l'onglet « Épargne / Allocations » était inopérante en usage réel, pour
trois raisons distinctes :

1. **Include absent** — sur un ledger dont `main.beancount` n'inclut pas
   `allocations_epargnes.beancount`, l'écriture ajoutait bien la ligne, mais le rechargement ne la
   lisait pas : l'enveloppe disparaissait, comme si la saisie avait été ignorée.
2. **Montant invisible** — lors d'une création, la ligne d'édition n'était rendue que tant que le nom
   était vide. Dès le nom validé (phase montant), la ligne quittait l'écran alors que le tampon
   recevait la frappe : l'écriture à Entrée fonctionnait, sans aucun retour visuel.
3. **Valeur préremplie concaténée** — le champ d'édition d'une enveloppe existante étant prérempli
   avec le montant courant, la frappe s'y ajoutait (« 1200 » + « 3000 » → « 12003000 »).

Les correctifs sont livrés (commits `1d5cbab`, `4628580`) pour débloquer l'usage. Ce change en trace les
conséquences : deux d'entre elles sont de **nouveaux comportements observables** (ajout automatique de
l'include dans `main.beancount`, remplacement de la valeur préremplie à la première frappe) et la
troisième fixe un **rendu** (ligne d'édition visible pendant toute la saisie).

## What Changes

- **Writer allocations** : si `main.beancount` n'inclut pas `allocations_epargnes.beancount`, l'include
  est ajouté dans la **même mutation atomique** que la ligne (jamais dupliqué), comme la règle déjà en
  place pour l'include d'une année de budget. Aucune écriture de `main.beancount` quand l'include est
  déjà présent.
- **Onglet Épargne / Allocations** : la ligne d'édition d'une nouvelle enveloppe reste affichée pendant
  les deux phases (nom, puis montant), avec le nom mémorisé et le montant rendu à chaque frappe ; le
  champ d'édition d'une enveloppe existante est prérempli et la première frappe remplace la valeur.
- **Tests** : non-régression sur les trois défauts (include ajouté et enveloppe visible après
  rechargement, montant rendu pendant la frappe, remplacement du préremplissage) ; les tests
  d'intégration ne dépendent plus du nombre exact d'enveloppes de l'exemple.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `garantir-integrite-ecritures` : le writer d'allocations ajoute lui-même l'include manquant
  (scénario « Include ajouté à la première écriture »).
- `consulter-tableau-de-bord` : onglet Épargne / Allocations — ligne d'édition visible pendant la
  création, valeur préremplie remplacée à la première frappe (scénarios « Édition inline » et
  « Création d'une nouvelle enveloppe » précisés).
- `ouvrir-ledger` : le fichier d'allocations peut être absent de `main.beancount` ; l'include est
  ajouté par le writer à la première écriture.

## Impact

- **Crates** : `household-core` (`allocations_writer.rs` : `main_inclut_allocations`, `ensure_include`,
  écriture via `edit_ledger_files`), `household-gui` (`views/epargne_allocations.rs` : rendu de la ligne
  d'édition, remplacement à la première frappe).
- **Fichiers du ledger** : `main.beancount` peut désormais être modifié (ajout d'un include) à la
  première écriture d'allocation — l'unique édition autorisée sur ce fichier.
- **Tests** : `household-core` (`write_allocation_ajoute_l_include_manquant`), `household-gui`
  (`gui_tui` : `epargne_allocations_new_montant_affiche`, `epargne_allocations_edit`, `epargne_crud`,
  `epargne_integration` ; `app.rs` : `ecriture_allocation_ajoute_l_include_et_devient_visible`).
- **Traçabilité** : correctifs écrits avant ce change (demande explicite de l'utilisateur : « ok trace
  dans openspec »). Le change décrit le comportement résultant ; l'archive reste à valider par un
  relecteur humain.
