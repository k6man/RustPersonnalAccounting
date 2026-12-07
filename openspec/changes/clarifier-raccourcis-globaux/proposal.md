# Proposition — clarifier les raccourcis globaux (q/r/l/n)

## Why

`q` est spécifié comme une issue universelle, mais il est avalé par les écrans
Import et Épargne ; sur le Journal, il a fallu un cas particulier dans `app.rs`
pour qu'il fonctionne. La cause est structurelle : les écrans qui délèguent
toutes leurs touches ne laissent passer que les commandes traitées après eux.
En parallèle, `r`, `l` et `n` ont à la fois un sens global et un sens local
(Journal, Git, Import, Épargne), sans que la priorité soit écrite : impossible
de savoir si l'absence d'effet sur un écran est un bug ou un choix.

## What Changes

- `q` quitte l'application depuis **tout écran**, y compris Journal, Import et
  Épargne, sauf lorsqu'une saisie de texte est active (formulaire Saisie,
  champs texte de la Saisie, message Git, filtre Journal, éditions Budget et
  Épargne, champ fichier ou correction Import). Sur Git, le bouton Commit ne
  capture pas `q`. `Ctrl+C` quitte toujours, y compris pendant une saisie.
- Le traitement de `q` est centralisé avant la délégation à l'écran, après la
  modale de confirmation ; le cas particulier du Journal est supprimé.
- La priorité de `r`, `l` et `n` est explicitée : **l'écran actif prime** quand
  il revendique la touche, sinon la commande globale s'applique. Les exceptions
  documentées : Journal (`r` réinitialise les filtres, `l` ouvre le panneau
  Ledger), Git (`r` actualise le statut), Import (`r` recharge les profils,
  `l`/`→` passe au profil suivant), Épargne (`n` crée une enveloppe).
- Ajout des scénarios « q depuis le Journal », « q dans un filtre » et
  « q depuis un écran qui capture localement les lettres ».
- Mise à jour de `AGENTS.md` (routing clavier) ; `README.md` n'est pas modifié.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `naviguer-application` : nouvelle exigence « q quitte depuis tout écran » et
  précision de la priorité écran actif / commandes globales pour `r`, `l`, `n`.

## Impact

- `crates/rpa-gui/src/app.rs` : prédicat de saisie de texte active (dont
  `ChampGit::Message`), `q` centralisé, suppression du cas particulier Journal.
- Tests de `app.rs` (tous les écrans et états de saisie) et marqueurs
  `// spec:` correspondants.
- `openspec/specs/naviguer-application/spec.md` (via le delta) et
  `openspec/specs-tests-non-couverts.txt` si la dette bouge.
- Aucun changement de format de ledger, de configuration ou de dépendance.
