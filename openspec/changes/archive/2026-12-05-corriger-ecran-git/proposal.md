# Proposal

## Why

L'écran Git ne décrit plus le dépôt qu'il affiche :

- l'historique est filtré sur le chemin `ledger` codé en dur (`worker.rs:809`), qui n'existe pas
  dans le dépôt du vrai ledger (`main.beancount` à la racine, ADR-004) : la liste est **toujours
  vide** ;
- un fichier non suivi (première transaction d'un nouveau mois) est compté dans « Fichiers » mais
  affiche **0 insertion / 0 suppression** (`resume_diff`, `git/lib.rs:276-290`) ;
- les fichiers en **conflit** de fusion et les changements de type sont silencieusement retirés du
  statut (`git/lib.rs:112-130`) : ils deviennent invisibles, le bouton « Commiter » reste actif,
  puis le commit est refusé par « rien à commiter » ;
- un nom de fichier non ASCII dans `transactions/AAAA/` provoque une **panique** par découpage
  d'octets (`&fichier[..2]`, `git/lib.rs:301-302`) ;
- un dépôt **sans aucun commit** affiche une erreur (`revwalk.push_head()`,
  `git/lib.rs:207-210`) au lieu d'un historique vide ;
- la documentation de `commit` annonce une protection TOCTOU « gardée côté app »
  (`git/lib.rs:153-155`) qui n'existe pas : `worker::git_resultat` valide puis indexe et commite
  sans verrou ni revalidation.

## What Changes

- L'historique est filtré sur les **chemins du ledger résolu** (racine du dépôt, `transactions/`,
  `budgets/`, `main.beancount`) et non sur un répertoire `ledger/` supposé.
- Le résumé du diff compte le **contenu des fichiers non suivis** (`show_untracked_content`).
- Le statut expose les états **conflit** et **changement de type** ; le commit est refusé tant qu'un
  conflit n'est pas résolu, avec un motif explicite.
- L'extraction du mois pour le message suggéré n'effectue plus de découpage d'octets et respecte
  l'accord du pluriel hors transactions (`(1 fichier)`).
- Un dépôt sans commit rend un historique vide (écran informatif), pas une erreur.
- La validation du ledger, l'indexation et le commit s'exécutent sous le **même verrou d'écriture**
  que les writers de `household-core` (ou la promesse TOCTOU est retirée de la documentation).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `valider-et-versionner` : « Statut par fichier » (conflits, changements de type),
  « Commit validé » (verrou de bout en bout, avertissements non bloquants, conflit),
  « Message suggéré » (robustesse non ASCII, pluriel) et « Historique et résumé de diff »
  (filtrage sur le ledger résolu, fichiers non suivis, dépôt sans commit).

## Impact

- **Crates touchées** : `household-git` (`statut`, `resume_diff`, `historique`, `commit`,
  `suggere_message`), `household-gui` (`worker::git_donnees` / `git_resultat`, `views/git`,
  message d'erreur de commit).
- **Format ledger** : aucun changement.
- **Dépendances** : aucune nouvelle ; le verrou peut réutiliser la primitive de
  `household-core::writer` (à exposer, pas à dupliquer).
