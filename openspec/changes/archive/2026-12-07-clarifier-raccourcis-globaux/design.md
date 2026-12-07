# Design — clarifier les raccourcis globaux

## Context

Voir `proposal.md` — Why. Le routage actuel délègue d'abord à l'écran actif ;
Saisie, Git, Import et Épargne retournent `false` après avoir consommé la
touche, donc `q` n'atteint jamais le bloc global. Le Journal a déjà un cas
particulier pour `q`/`l`. Les commandes `r`, `l` et `n` ont des sens locaux
dans quatre écrans, et le contrat n'est écrit nulle part.

## Goals / Non-Goals

**Goals :**

- `q` identique sur tous les écrans, sans cas particulier par écran.
- Priorité `r`/`l`/`n` écrite et testée, sans retirer les raccourcis locaux.
- Scénario « q depuis le Journal » traçable, plus les états de saisie.

**Non-Goals :**

- Aucun nouveau raccourci (pas de Ctrl+R/Ctrl+L/Ctrl+N).
- Pas de changement des raccourcis locaux existants.
- Pas d'ajout de `r/l/n` à la barre d'aide (elle reste minimale).

## Decisions

### 1. `q` traité avant la délégation, avec un prédicat de saisie

Dans `App::on_key`, après la modale de confirmation et les onglets, avant la
délégation par écran :

```
if key == q && !self.saisie_texte_active() { return true; }
```

`saisie_texte_active()` est vrai pour :

| Écran | Condition |
|---|---|
| Saisie | champ texte ou éditeur de posting (`saisie_texte_active()`) |
| Git | `champ_actif == ChampGit::Message` (bouton Commit : non) |
| Journal | `champ_filtre_actif.is_some()` |
| Budget | édition cellule/commentaire, confirmation ou duplication ouvertes |
| Import | `correction.is_some()` ou `champ_fichier.focused` |
| Épargne | `edition.is_some()` |

Sur Git, seul le champ message capture `q` : le bouton Commit n'est pas une
saisie, donc `q` y quitte l'application. Le prédicat lit `champ_actif`, pas
l'écran seul.

Le cas particulier `q` du Journal est supprimé ; `l` y reste. Le `q` du bloc
global final est supprimé (il devient inatteignable et trompeur).

**Alternative rejetée** : ajouter `q` dans chaque vue. C'est ce qui a produit
l'oubli Import/Épargne ; le prédicat central rend l'oubli visible et testable.

**Alternative rejetée** : traiter `q` avant la modale. Une confirmation de
suppression se ferme sur n'importe quelle touche ; `q` doit annuler, pas tuer
l'application.

### 2. `r`/`l`/`n` : l'écran actif prime, le global est le repli

Aucun code de routage ne change : les vues continuent de retourner une action
ou de consommer. La spec fixe la règle et les exceptions :

- Journal : `r` réinitialise les filtres, `l` ouvre le panneau Ledger.
- Git : `r` actualise le statut.
- Import : `r` recharge les profils, `l`/`→` passe au profil suivant.
- Épargne : `n` crée une enveloppe.
- Ailleurs : `r` recharge le ledger, `l` ouvre le panneau, `n` ouvre la Saisie.

**Alternative rejetée** : rendre `r/l/n` globaux partout. Cela supprimerait des
raccourcis utiles (réinitialiser les filtres, recharger les profils, créer une
enveloppe) et casserait des gestes documentés par les vues.

### 3. Tests au niveau `App`, pas dans les vues

Les scénarios portent sur le routage : on appelle `App::on_key` avec l'écran et
l'état voulus, puis on vérifie le retour (`true` = quitter), l'écran actif, le
filtre ou le panneau. Les tests de vue existants restent inchangés.

## Risks / Trade-offs

- **`q` pendant un import en cours** → le processus quitte alors que le worker
  peut écrire. Les writers sont atomiques (tmp + rename) et Ctrl+C avait déjà
  ce comportement ; on l'assume et on ne bloque pas `q` pendant le chargement.
- **`q` sur Git** → texte uniquement quand le champ message a le focus ; sur le
  bouton Commit, `q` quitte et un message non commité est perdu, comme avec
  Ctrl+C. C'est le prix de la règle « hors saisie, `q` quitte ».
- **Nouveaux scénarios** → sans marqueurs, la dette grandirait. Chaque scénario
  ajouté reçoit son test et son `// spec:` dans le même change.

## Migration Plan

Aucune migration de données. Le changement est interne à la TUI ; un
utilisateur ne voit que `q` qui fonctionne sur Import/Épargne.
