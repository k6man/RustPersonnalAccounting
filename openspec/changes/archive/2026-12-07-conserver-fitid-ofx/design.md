# Design — conserver les FITID OFX

## Décision

Le FITID est conservé comme **lien** Beancount (`^ofx-…`) sur la transaction,
pas comme métadonnée `fitid: "…"`.

- C'est la forme produite par `rledger extract` épinglé : rien à réécrire côté
  moteur, et le lien est déjà affiché et édité par l'écran Saisie.
- Un lien est un identifiant de transaction au sens de Beancount : il ne
  duplique pas la sémantique d'une métadonnée de posting et reste visible dans
  le journal.
- `garantir-integrite-ecritures` accepte déjà les liens : `Brouillon::vers_transaction`
  appelle `Transaction::set_links`. Aucun writer n'est concerné.

## Parsing

`rledger extract` écrit l'en-tête ainsi (OFX) :

```beancount
2026-04-14 * "BOULANGERIE" "BOULANGERIE - CB BOULANGERIE" ^ofx-CM-20260414-1
```

`parser_ligne_entete` sépare déjà date, flag, puis le reste. Le reste contient
des chaînes entre guillemets (« tiers », « libellé ») et, éventuellement, des
liens. `liens_entete` parcourt ce reste **hors chaînes** et retient les jetons
préfixés par `^` : un `^` dans un libellé reste du texte, et un libellé entre
guillemets n'est jamais pris pour un lien.

Les tags (`#…`) restent ignorés : `rledger extract` n'en produit pas pour les
profils livrés, et en inventer un comportement non demandé élargirait le change.

## Effets de bord examinés

- **Doublons** : `marquer_doublons` compare date, compte, montant, devise et
  libellé — le lien n'entre pas dans la clé, donc le réimport d'un relevé déjà
  importé reste détecté exactement comme avant.
- **Format du ledger** : une ligne importée depuis un OFX porte désormais un
  lien. `rledger check` l'accepte, et le ledger d'exemple n'est pas modifié par
  ce change (les tests écrivent dans un scratch).
- **Édition ultérieure** : `depuis_ligne` restitue déjà les liens (`^…`) dans le
  brouillon, donc éditer une transaction importée ne perd pas son FITID.

## Alternatives écartées

- **Métadonnée `fitid`** : demande un nouveau champ dans le formulaire, un
  parsing propre aux OFX et une décision sur son affichage ; aucun besoin ici.
- **Ignorer les liens** (statu quo) : laisse la tâche 3.3 fausse et perd
  l'identifiant bancaire à l'écriture.
