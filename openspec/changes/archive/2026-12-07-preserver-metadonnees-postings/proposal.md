# Proposition — conserver les métadonnées et commentaires de posting

## Why

`openspec/GAPS.md` porte encore un écart ouvert : « les métadonnées de posting et ses commentaires
restent hors périmètre du formulaire et sont perdus à la réécriture ». Le code le confirme :
`PostingVue` (`viewmodel.rs:291`) et `PostingOrigine` (`saisie.rs:35`) ne transportent que compte,
montant, prix et coût, et `vers_transaction` reconstruit chaque posting par `Posting::new`. Or
rustledger 0.25 garde ces informations (`Posting.meta`, `Posting.comments` — commentaires avant la
ligne et en fin de ligne) et le formateur les réécrit (`format/directives.rs`, `metadata_lines`).
Ouvrir une transaction annotée depuis le journal puis l'enregistrer sans rien changer efface donc des
données saisies à la main, sans avertissement : c'est une perte silencieuse sur le chemin d'écriture,
la même classe que la devise avant `corriger-exactitude-chiffres`.

Le même détour par le texte de l'extraction a un second défaut : `parser_posting`
(`worker.rs:1401`) prend le premier token de **toute** ligne indentée pour un compte. Une ligne
`; commentaire` ou `idon: "0123"` devient donc un posting — le compte s'appelle `;`. Le moteur
épinglé n'émet ni commentaire ni métadonnée dans `rledger extract`, donc l'entrée est défensive ;
mais le parseur ne doit pas inventer de posting sur ce qu'il ne comprend pas.

## What Changes

- `PostingVue` et `PostingOrigine` transportent les métadonnées et les commentaires du posting ; comme
  pour le prix et le coût, `vers_transaction` les rejoue **seulement** quand le compte et le texte du
  montant n'ont pas bougé. Une ligne retapée produit un posting neuf, sans héritage.
- `parser_posting` reconnaît les lignes qui ne sont pas des postings (commentaire `;`, métadonnée
  `clé: valeur`) et les ignore explicitement au lieu d'en faire des comptes.
- Delta `saisir-transaction` : `MODIFIED` de `Fidélité de l'édition` — métadonnées et commentaires
  ajoutés à ce qui est conservé, avec deux scénarios de plus (conservation à l'identique, non-report
  sur une ligne modifiée).
- Hors périmètre, signalé sans être traité : le flag de posting (`!` sur la ligne) est perdu lui
  aussi, et les commentaires de transaction hors postings. À ouvrir séparément si le besoin se
  présente.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `saisir-transaction` : `Fidélité de l'édition` — métadonnées et commentaires de posting conservés.
  `importer-releve` reste inchangée : la correction du parseur d'extraction est défensive, aucune
  scénario ne promet un comportement sur une entrée que le moteur ne produit pas.

## Impact

- `crates/rpa-gui/src/saisie.rs` : `PostingOrigine`, `vers_transaction`.
- `crates/rpa-gui/src/viewmodel.rs` : `PostingVue` et sa construction depuis le snapshot.
- `crates/rpa-gui/src/worker.rs` : `parser_posting` (lignes non-posting ignorées).
- Tests : `tests/saisie.rs` (round-trip d'un posting annoté), `tests/import_gui.rs` ou unitaire
  `worker` (ligne commentée ou métadonnée non prise pour un compte), un test de non-régression sur
  l'édition depuis le journal.
- Format du ledger : inchangé pour une transaction non annotée ; une transaction annotée conserve sa
  forme au lieu de la perdre. Aucun writer modifié — le bloc canonique reste celui de rustledger.
- `openspec/GAPS.md` : l'écart « édition des postings » passe en historique à l'archive.
