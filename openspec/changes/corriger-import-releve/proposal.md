# Proposal

## Why

L'écran Import ne peut pas fonctionner de bout en bout aujourd'hui :

- `rledger extract` 0.24 sort systématiquement une contrepartie **sans montant** (`Expenses:Unknown`,
  posting élidé). `parser_posting` exige un montant et jette la ligne : la contrepartie est perdue,
  la colonne « Contrepartie » réaffiche le compte cible et le brouillon à un seul posting est refusé
  à l'écriture (« déséquilibre »).
- Une en-tête à **deux chaînes** (`payee` puis `narration`) est mal découpée (`splitn(3, ' ')`) :
  le libellé écrit dans le ledger contient les guillemets internes et le tiers est perdu.
- Après un `Refuse`, un `Echec` ou une écriture, seul `LoadOutcome::Importe` est transmis à l'état de
  l'écran : `en_chargement` reste vrai et l'onglet est figé (seul Échap affiche « import annulé »),
  sans afficher le motif réel dans le panneau.
- La preview passe à la table une **fenêtre** de lignes alors que `TableState::selected` est un index
  global : après défilement, la ligne surlignée et la ligne actionnée (Espace, `e`, `c`) divergent.
- `options: HashMap<String, String>` fait échouer la désérialisation dès qu'une option est un
  booléen, un nombre ou une liste — cas documentés par l'exemple (`skip_rows = 0`,
  `skip_header = false`, `mappings = []`) : la configuration entière retombe silencieusement sur une
  liste vide de profils.
- L'`importers.toml` livré en exemple est refusé par `rledger 0.24` (`use_merchant_dict = "true"`
  attendu booléen, puis `invert_sign` inconnu) : même une extraction correcte ne peut pas démarrer
  avec le ledger d'exemple.
- Le scénario « Réimport du même relevé » (doublons décochés par défaut) n'est pas implémenté :
  `LoadOutcome::Importe` ne transporte aucune information par ligne.

## What Changes

- L'extraction conserve les postings élidés (compte sans montant) : le brouillon porte la
  contrepartie réelle, la colonne « Contrepartie » l'affiche et l'écriture reste équilibrée.
- Les en-têtes à une ou deux chaînes sont analysées : `payee` → tiers, `narration` → libellé, sans
  guillemets parasites ; le repli « Tiers - Libellé » est conservé.
- Tout résultat d'import (succès, refus, échec) remet l'écran hors chargement et affiche son motif
  dans le panneau de l'onglet ; l'onglet redevient immédiatement utilisable.
- La sélection de la preview reste alignée sur les lignes affichées quel que soit le défilement.
- Sans profil chargé, choisir un fichier refuse l'import avec un message explicite au lieu de rester
  en chargement ; les profils ne sont plus relus à chaque image.
- `importers.toml` accepte des options typées (booléen, nombre, liste) sans perdre les profils ; une
  configuration illisible est signalée (pas d'écran vide silencieux) ; l'exemple livré est compatible
  `rledger 0.24`.
- Le réimport marque les lignes déjà présentes comme doublons et les décoche par défaut.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `importer-releve` : le requirement « Import de relevé » précise la conservation des postings
  élidés et l'analyse des en-têtes à deux chaînes ; deux requirements ajoutés couvrent la
  configuration d'import typée et l'état de l'écran Import (chargement, erreurs, sélection).

## Impact

- **Crates** : `household-gui` (`worker.rs` : parseur de sortie, `app.rs` : transmission des
  résultats, `views/import.rs` : état, table), `household-core` (`importer.rs` : modèle
  d'options).
- **Données** : `examples/ledger/importers.toml` (types des options, champs acceptés par
  `rledger 0.24`) et, le cas échéant, `importers.toml` du vrai ledger.
- **Format ledger** : inchangé ; l'extraction produit des brouillons, l'écriture reste le chemin
  standard de `garantir-integrite-ecritures`.
