# Design

## 1. Empreinte du bloc (B1)

Les offsets de `Span` ne sont valides que pour les octets chargés. Au chargement, pour chaque fichier
source, on lit le fichier une fois, on découpe chaque directive avec le même `split_directive_block`
que le writer et on enregistre une empreinte (hash du corps logique, sans la suite ni l'espacement
de queue) à côté de `(fichier, span)` dans la source map du `Snapshot`.

À l'écriture, `rewrite_span` reçoit l'empreinte attendue, recalcule celle du bloc à la span courante
et refuse par `CoreError::Writer("fichier modifié depuis le chargement — rechargez")` si elles
diffèrent. Le message nomme le fichier concerné, jamais le scratch.

Alternative écartée : comparer date + narration. Trop faible (deux transactions identiques le même
jour) et ne protège pas le remplacement.

## 2. Tout-ou-rien multi-fichiers (B2)

`edit_ledger_files` passe à trois phases après la pré-vérification :

1. **Préparation** : écrire tous les temporaires (`write` + `sync_all`), y compris ceux dont le
   répertoire cible doit être créé. Un `EACCES` ici n'a encore touché aucun fichier réel.
2. **Sauvegarde + rename** : pour chaque cible, conserver une copie de l'original (hard link si
   possible, sinon copie) dans le répertoire temporaire, puis renommer tous les temporaires.
3. **Revalidation** : si `Snapshot::load` échoue ou si `!is_valid()`, restaurer les originaux depuis
   les sauvegardes et renvoyer l'erreur.

Si un rename échoue, les cibles déjà renommées sont restaurées avant de renvoyer l'erreur.

Limite assumée : une coupure de courant entre deux `rename` peut laisser un état partiel. Un journal
de reprise (fichier d'intentions rejoué au démarrage) est hors périmètre ; la préparation en amont
supprime la cause observée (permission refusée sur un répertoire cible).

## 3. Commit validé (B3)

`git_resultat` remplace `Snapshot::load(main).is_err()` par un chargement puis un contrôle
`is_valid()`. Le refus liste les erreurs fatales (`code @ fichier : message`) et rappelle « commit
refusé — corrigez avant de commiter ». Les avertissements seuls restent acceptés.

## 4. Clé de diagnostic indépendante du scratch (M6)

`CleDiagnostic` ne stocke plus le chemin tel que fourni par le loader mais le chemin **relatif au
répertoire du ledger** quand il est sous ce répertoire (sinon le chemin absolu), avec des séparateurs
normalisés. Le message est conservé tel quel : il ne contient pas le chemin du scratch, seulement
des comptes, dates et montants.

## 5. Includes (M7, M8)

- `allocations_writer::include_cible` devient l'unique parseur d'include (`include`, espaces
  quelconques, guillemets, commentaire de fin de ligne toléré) ; `writer::include_path` disparaît.
- Couverture d'une année : un include couvre le fichier mensuel cible s'il s'agit du glob
  `transactions/AAAA/*.beancount`, du glob toutes années `transactions/*/*.beancount`, ou du fichier
  mensuel exact. Un include explicite d'un **autre** mois ne couvre pas l'année.
- Si l'année n'est couverte que par des includes de fichiers mensuels explicites, l'include ajouté
  est celui du fichier cible (`transactions/AAAA/MM.beancount`), pas le glob : ajouter le glob
  chargerait deux fois les mois déjà inclus (`Duplicate filename parsed`).
- Sinon, l'include ajouté reste `transactions/AAAA/*.beancount`, trié parmi les includes d'années.

## 6. Suppression de la dernière transaction (M9)

Dans la copie scratch, un contenu vide écrit un fichier vide au lieu de supprimer la cible, comme le
fait l'écriture réelle. Un fichier vide satisfait un glob comme un include explicite.

## 7. Allocations (M19)

- **Cible** : `allocations_file(main)` lit les includes de `main.beancount` et renvoie
  `racine.join(chemin_inclus)` pour le premier include qui désigne `allocations_epargnes.beancount`
  (y compris dans un sous-répertoire). Sans include, la cible reste `racine/allocations_epargnes.beancount`
  et l'include est ajouté par la mutation.
- **Devise** : `parse_allocations` ne retient que les montants en `EUR` ; une directive dans une
  autre devise est ignorée (les totaux de la vue sont en euros, comme les soldes d'épargne).
- **Date** : la ligne est datée du jour, sauf si l'enveloppe possède déjà une ligne postérieure au
  jour ; elle est alors datée de cette dernière date et insérée après elle, pour que la dernière
  valeur datée soit bien la nouvelle.
- **Directive écrite à la main** : le nom est extrait en analysant date ISO, mot-clé `custom`, chaîne
  de type puis chaîne de nom, indépendamment des espaces.
- **Sélection** : après suppression, l'index de sélection est ramené dans les bornes de la liste.

## 8. Tests

Tests de non-régression dans `crates/rpa-core/tests/writer.rs` (span périmée, permissions,
diagnostic préexistant, includes, suppression), dans les modules `allocations` /
`allocations_writer`, et dans `crates/rpa-gui/tests/rapports_git.rs` pour le commit invalide.
Chaque scénario de spec ajouté reçoit son marqueur `// spec: …`.
