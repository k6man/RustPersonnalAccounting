# Tasks

## 1. Parseur de la sortie d'extraction (household-gui)

- [ ] 1.1 Conserver les postings élidés : un posting dont le compte est suivi d'un autre posting (ou
      de la fin du bloc) et sans montant devient un posting de montant zéro, marqué comme
      contrepartie — vérifier : test du parseur sur une sortie réelle
      (`Assets:Boursorama:Cheque -45.67 EUR` + `Expenses:Unknown`) → 2 postings, contrepartie
      `Expenses:Unknown`
- [ ] 1.2 Analyser les en-têtes à une ou deux chaînes : `payee` → tiers, `narration` → libellé,
      guillemets retirés, repli « Tiers - Libellé » conservé — vérifier : test du parseur sur
      `2026-04-10 * "Supermarche" "CB SUPERMARCHE"` → tiers `Supermarche`, libellé
      `CB SUPERMARCHE`
- [ ] 1.3 Un brouillon issu d'un posting élidé reste équilibré et écrit ses deux postings (la
      contrepartie reçoit l'opposé du montant réel) — vérifier :
      `cargo test -p household-gui import_`

## 2. État de l'écran Import

- [ ] 2.1 Transmettre tous les résultats à l'état de l'écran (`Importe`, `Refuse`, `Echec`) et
      remettre `en_chargement` à faux dans tous les cas — vérifier : test d'état, un `Refuse` puis
      une touche `f` rouvre l'explorateur sans passer par Échap
- [ ] 2.2 Afficher le motif du refus / de l'échec dans le panneau de l'écran Import (et non
      seulement dans la barre flash globale) — vérifier : test de rendu, le message apparaît dans
      le panneau
- [ ] 2.3 Sans profil chargé, choisir un fichier refuse l'import avec un message explicite et laisse
      l'écran utilisable — vérifier : test d'état `etat.profils.clear()` → `ImporterFichier` →
      message d'erreur, `en_chargement == false`
- [ ] 2.4 Ne relire les profils qu'une fois (chargement explicite ou bouton `r`), plus à chaque
      rendu — vérifier : test de rendu, la résolution n'est pas relue après le premier dessin
- [ ] 2.5 Aligner la sélection de la preview sur les lignes affichées : la table reçoit des lignes
      dont l'index correspond à `TableState::selected` (fenêtre locale ou table complète) —
      vérifier : test de rendu avec `defilement > 0`, la ligne surlignée est la ligne sélectionnée
      et `Espace` agit sur elle

## 3. Détection des doublons

- [ ] 3.1 Transporter l'information « doublon » par brouillon depuis l'extraction
      (`--existing`), initialiser `incluses[i] = false` pour ces lignes — vérifier : test d'état,
      deux lignes marquées doublons → `nb_incluses()` = total - 2
- [ ] 3.2 Afficher la marque « doublon » dans la preview et permettre de réinclure la ligne à la
      main (Espace) — vérifier : test de rendu + bascule d'inclusion

## 4. Configuration d'import (household-core)

- [ ] 4.1 Remplacer `HashMap<String, String>` par une valeur d'option typée (chaîne, booléen,
      nombre, liste) désérialisable depuis TOML, sans perdre les autres profils — vérifier : test de
      chargement avec `skip_rows = 0`, `skip_header = false`, `mappings = []`
- [ ] 4.2 Signaler une configuration illisible (profil concerné et motif) au lieu d'une liste vide
      silencieuse — vérifier : test de chargement d'un TOML invalide → message exposé, pas de panique
- [ ] 4.3 Mettre `examples/ledger/importers.toml` en conformité `rledger 0.24` (booléens non
      quotés, champs existants : `invert_amounts` et non `invert_sign`, options autorisées
      uniquement) — vérifier : `rledger extract --config examples/ledger/importers.toml
      --list-importers` liste les 9 profils (commande à documenter dans le test/golden)
- [ ] 4.4 Conserver la construction des arguments d'extraction (`--config`, `--profile`,
      `--account`, `--currency`) — vérifier : `cargo test -p household-core importer`

## 5. Vérification

- [ ] 5.1 `just check` complet (fmt, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert
- [ ] 5.2 Marqueurs `// spec:` sur chaque nouveau scénario — vérifier : `just verifier-specs` ne
      signale aucun scénario ajouté comme non couvert

## Workflow follow-up

- Passer l'archive (`openspec archive corriger-import-releve`) dans le dernier commit du change.
