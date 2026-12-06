# Proposal

## Why

La revue complète de la 0.2.2 (2026-12-06) a trouvé neuf défauts sur le chemin d'écriture et sur la
validation avant commit. Trois peuvent corrompre ou perdre silencieusement des écritures, les autres
refusent des écritures légitimes ou les rendent invisibles :

1. **Span périmée** : le writer découpe le fichier aux offsets d'octets du `Snapshot` chargé sans
   vérifier que le bloc visé est bien la transaction. Fichier modifié entre-temps (éditeur,
   `git checkout`, watcher en retard) → suppression/remplacement au mauvais endroit, `Ok`, ledger
   toujours « valide ». Reproduit par sonde.
2. **Écriture multi-fichiers non atomique** : les fichiers sont écrits un par un après la
   pré-vérification. Un `EACCES` sur le second répertoire laisse le premier déjà réécrit : la
   transaction a disparu du ledger. Reproduit par sonde.
3. **Commit d'un ledger invalide** : l'écran Git ne refuse que `Snapshot::load` en `Err` ; un ledger
   chargé mais invalide (assertion fausse, compte jamais ouvert) passe, puis est indexé et committé.
   Contredit `valider-et-versionner/Commit validé` et ADR-002.
4. **Erreur fatale préexistante** : la clé de diagnostic inclut le chemin absolu du fichier. La
   baseline (ledger réel) et la copie scratch ne peuvent jamais s'annuler, donc une erreur fatale
   déjà présente verrouille définitivement toutes les écritures — contrairement à la règle « un
   diagnostic préexistant MUST NOT bloquer ». Reproduit par sonde.
5. **Include d'année reconnu à l'octet près** : `include  "transactions/2026/*.beancount"` (deux
   espaces) ou avec un commentaire n'est pas vu, un second include est ajouté et le chargement échoue
   en `Duplicate filename parsed`. Le writer d'allocations, lui, tolère ces formes : deux parseurs
   divergent pour le même concept.
6. **Include mensuel explicite pris pour une année couverte** : `include
   "transactions/2026/01.beancount"` suffit à considérer 2026 couverte ; une transaction de février
   est écrite dans `02.beancount`, jamais incluse, invisible au rechargement. Reproduit par sonde.
7. **Suppression de la dernière transaction d'un fichier sans en-tête** : la pré-vérification
   supprime le fichier vide du scratch, l'écriture réelle le laisse vide ; le scratch échoue en
   `include pattern … does not match any files`, l'écriture est refusée. Reproduit par sonde.
8. **Allocations : écritures ignorées ou perdues** :
   - un include dans un sous-répertoire est accepté à la lecture mais `allocations_file()` écrit
     toujours à la racine → écriture invisible ;
   - `parse_allocations` ignore la devise : `100 USD` compte comme 100 EUR ;
   - une enveloppe déjà datée dans le futur garde sa valeur : l'édition renvoie `Ok` sans effet ;
   - la suppression exige la sous-chaîne exacte `custom "allocation" "` : une ligne écrite à la main
     avec un autre espacement survit ;
   - après suppression, la sélection n'est pas bornée et peut pointer hors liste.
9. **Rien ne couvre ces cas** : `just check` est vert aujourd'hui, ce lot ajoute les tests de
   non-régression correspondants.

## What Changes

- Toute réécriture par span vérifie l'**empreinte du bloc** enregistrée au chargement ; en cas
  d'écart, refus explicite (`CoreError::Writer`) sans aucune écriture.
- Les mutations multi-fichiers deviennent tout-ou-rien en pratique : tous les temporaires sont
  écrits avant le premier rename, et les originaux sont restaurés si un rename ou la revalidation
  échoue.
- Le commit de l'écran Git refuse un snapshot chargé mais invalide (`!is_valid()`) et cite les
  diagnostics.
- La clé de comparaison des diagnostics utilise le chemin **relatif au répertoire du ledger** (et le
  message sans chemin de scratch), de sorte qu'un diagnostic préexistant s'annule entre la baseline
  et la copie scratch.
- Un parseur d'include unique remplace les deux variantes divergentes ; l'année n'est considérée
  couverte que si un include (glob ou fichier) couvre le fichier mensuel cible ; un include mensuel
  explicite n'empêche pas un autre mois d'être rendu lisible.
- La pré-vérification écrit un fichier vide (au lieu de le supprimer) quand une suppression vide un
  fichier : même état que l'écriture réelle.
- Allocations : la cible est le fichier réellement inclus (y compris dans un sous-répertoire), les
  directives sont reconnues quel que soit leur espacement, la devise non-EUR est ignorée, une
  enveloppe datée dans le futur reste modifiable, et la sélection est bornée après suppression.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `garantir-integrite-ecritures` : « Écriture canonique et chirurgicale » (include reconnu quel que
  soit son formatage, couverture réelle de l'année), « Pré-vérification sur copie scratch »
  (diagnostic préexistant indépendant du scratch), « Atomicité et revalidation » (aucun fichier
  modifié si l'un ne peut pas l'être), « Suppression par span » (empreinte vérifiée, fichier vide
  conservé), « Writer pour allocations_epargnes.beancount » (cible réellement incluse, directive
  écrite à la main).
- `valider-et-versionner` : « Commit validé » précise qu'un ledger chargé mais invalide est refusé.
- `epargne-allocations` : « Lecture du fichier allocations » (devise non-EUR ignorée), « Écriture
  d'une allocation » (une édition sur une enveloppe datée dans le futur prend effet).

## Impact

- **Crates touchées** : `rpa-core` (`snapshot`, `writer`, `allocations`, `allocations_writer`),
  `rpa-gui` (`worker` pour le commit, `views/epargne_allocations` pour la sélection).
- **Format ledger** : inchangé pour les écritures normales ; un include de mois explicite peut être
  ajouté quand l'année n'est couverte que par des includes de fichiers précis (aucun doublon de
  chargement).
- **API publique** : `Snapshot` expose l'empreinte de bloc utilisée par les writers ; aucune
  signature publique existante ne change.
- **Comportement visible** : messages d'erreur nouveaux pour un fichier modifié entre chargement et
  écriture, et pour un commit refusé sur ledger invalide.

## Hors périmètre

Les lots 2 à 4 de la revue (fonctionnalités non branchées, robustesse des écrans, documentation et
specs périmées, B4 profils d'import, B5 commentaire de fin de ligne budget) ne sont pas traités ici.
