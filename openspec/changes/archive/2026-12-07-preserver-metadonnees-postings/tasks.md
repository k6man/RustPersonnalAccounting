# Tasks — conserver les métadonnées et commentaires de posting

## 1. Lecture du journal

- [x] 1.1 Ajouter à `PostingVue` (`viewmodel.rs`) les métadonnées et les commentaires du posting, dans la forme brute que rustledger expose (`Posting.meta`, `Posting.comments` : avant la ligne + en fin de ligne), et les remplir dans `build`.
- [x] 1.2 Les transporter dans `PostingOrigine` (`saisie.rs`) lors du préremplissage (`depuis_ligne`).

## 2. Réécriture

- [x] 2.1 Dans `vers_transaction`, rejouer métadonnées et commentaires sous la même garde que prix et coût : compte identique **et** texte du montant inchangé.
- [x] 2.2 Vérifier qu'une ligne retapée ne les hérite pas (posting neuf, aucune métadonnée fantôme).
- [x] 2.3 Vérifier que l'écriture reste possible sur un posting annoté (le formateur de rustledger réécrit `meta` et `comments`, aucun writer à toucher).

## 3. Parseur d'extraction

- [x] 3.1 `parser_posting` (`worker.rs`) : ignorer une ligne indentée qui commence par `;` (commentaire) ou qui a la forme `clé: valeur` (métadonnée), au lieu d'en faire un compte.
- [x] 3.2 Ne pas produire d'avertissement trompeur pour ces lignes ; garder l'avertissement pour un vrai posting illisible.

## 4. Tests

- [x] 4.1 `tests/saisie.rs` : un posting portant `idon: "2026-0001"` et un commentaire ressort identique après `vers_transaction` sans modification (marqueur `// spec: saisir-transaction/Fidélité de l'édition/Métadonnées et commentaires conservés`).
- [x] 4.2 `tests/saisie.rs` : changer le montant d'un posting annoté ne reporte ni métadonnée ni commentaire.
- [x] 4.3 Test unitaire `worker` : `ligne_non_posting` reconnaît commentaire et métadonnée et laisse passer un compte (hors spec, garde-fou).

## 5. Vérification

- [x] 5.1 `cargo test -p rpa-gui --test saisie` et le test unitaire du worker verts.
- [x] 5.2 `just check` vert, traçabilité à jour (248 scénarios · 180 couverts · 68 en dette).
- [x] 5.3 `openspec validate --all --strict` sans erreur (14/14).

## Workflow follow-up

- Relire, puis archiver dans le dernier commit du change.
- `openspec/GAPS.md` : « édition des postings » déplacé en historique, en nommant ce qui reste ouvert (flag de posting, commentaires de transaction).
