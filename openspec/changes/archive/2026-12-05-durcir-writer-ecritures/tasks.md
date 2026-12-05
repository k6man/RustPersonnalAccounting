# Tasks

## 1. Une cible, un patch

- [x] 1.1 `edit_ledger_files` : détecter les cibles déjà présentes dans la mutation ; fusionner
      explicitement les patches d'une même cible (ou refuser si la fusion est impossible) au lieu
      d'appliquer deux fois le contenu disque — vérifier :
      `cargo test -p household-core replace_transaction_vers_annee_non_incluse` passe et
      n'écrit plus de doublon
- [x] 1.2 Test de non-régression : transaction écrite dans `main.beancount`, remplacée vers une
      année non incluse → l'ancienne disparaît, la nouvelle apparaît une seule fois —
      vérifier : `cargo test -p household-core`

## 2. Chemins et copie scratch

- [x] 2.1 Résolution des cibles : canoniser la racine du ledger et exprimer toute cible dans le
      même référentiel, y compris quand `main.beancount` est passé en relatif — vérifier :
      `cargo test -p household-core append_ledger_neuf_chemin_relatif`
- [x] 2.2 `copy_tree` : limiter la copie scratch aux fichiers nécessaires au chargement
      (`.beancount`, `.toml`, options du ledger), ignorer `.git` et les caches, refuser de
      suivre les liens symboliques (copie ou erreur explicite) — vérifier :
      `cargo test -p household-core precheck_ignore_git_et_liens_symboliques`
- [x] 2.3 Vérifier que la durée de pré-vérification baisse sur un dépôt réel (mesure avant/après
      sur `examples/ledger` complété d'un faux `.git` volumineux) — vérifier : chiffres reportés
      dans la tâche. **Mesure** (scratch : 50 objets de 2 Mio + 2 000 fichiers de 2 Kio dans
      `.git/objects` + PDF de 5 Mio, pré-vérification à vide, 3 passes) : avant **233 / 249 /
      231 ms**, après **4,0 / 3,5 / 5,2 ms** (APFS clone les copies de gros fichiers, le gain
      vient surtout des 2 000 fichiers évités et des pièces jointes).

## 3. Espacement canonique

- [x] 3.1 `insert_sorted` : ne plus ajouter de saut de ligne après un bloc déjà terminé par
      `\n` ; garantir une seule ligne vide entre blocs et un seul `\n` final, y compris après
      plusieurs insertions successives — vérifier :
      `cargo test -p household-core espacement_canonique_apres_insertions`
- [x] 3.2 Aligner `allocations_writer::normalise` sur le même invariant (la compensation locale
      devient inutile) — vérifier : tests allocations verts
- [x] 3.3 Inspecter un fichier mensuel écrit par les tests et comparer au style de
      `examples/ledger/transactions/` — vérifier : une seule ligne vide entre blocs

## 4. Includes et allocations

- [x] 4.1 Reconnaître `include "allocations_epargnes.beancount"` avec espaces multiples,
      guillemets et commentaire de fin de ligne (analyse du préfixe, pas comparaison exacte) —
      vérifier : `cargo test -p household-core include_allocation_formate_differemment`
- [x] 4.2 Ne jamais dupliquer l'include (test avec include déjà présent sous un autre
      formatage) — vérifier : le snapshot rechargé contient une seule fois le fichier, sans
      `Duplicate filename parsed`
- [x] 4.3 `remove_allocation` : ne conserver que la dernière ligne de chaque autre enveloppe,
      conformément au requirement, et mettre à jour le test de suppression — vérifier :
      `cargo test -p household-core remove_allocation`

## 5. Verrou

- [x] 5.1 Rendre la reprise d'un verrou périmé atomique : un seul processus peut le retirer et
      le verrou frais d'un autre processus n'est jamais supprimé — vérifier :
      `cargo test -p household-core verrou_perime_reprise_unique` (test concurrent)
- [x] 5.2 Vérifier le cas nominal : verrou tenu par un autre processus → attente puis erreur
      après `LOCK_ATTEMPTS`, sans écriture — vérifier : test existant vert

## 6. Vérification et documentation

- [ ] 6.1 `just check` complet (à lancer par l'agent principal) (fmt-check, clippy `-D warnings`, tests workspace,
      `rledger check`, `openspec validate`, `verifier-specs`) — vérifier : vert
- [x] 6.2 Mettre à jour les commentaires de `writer.rs` qui documentent l'ancien comportement
      (espacement, copie de tout le répertoire, atomicité logique) — vérifier : plus de
      commentaire faux
- [x] 6.3 Ajouter les marqueurs `// spec:` des scénarios ajoutés aux tests correspondants —
      vérifier : `just verifier-specs`

## Workflow follow-up

- Passer l'archive (`openspec archive durcir-writer-ecritures`) dans le dernier commit du change.
