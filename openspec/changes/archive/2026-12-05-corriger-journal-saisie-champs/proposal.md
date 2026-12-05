# Proposal

## Why

La revue de code du 2026-12-05 a confirmé plusieurs défauts d'usage dans le journal et la saisie :

- les bornes de date et de montant du journal ne conservent que la valeur **parsée** : tant qu'une date
  n'est pas complète, chaque frappe repart de zéro, et un montant décimal (`38,50`) est effacé. Ces
  filtres sont donc inutilisables à la frappe ; `montant_optionnel` remplace en plus toutes les virgules
  (`1 234,56` → invalide) et une saisie invalide désactive le filtre sans le dire.
- les zones cliquables des lignes du journal ignorent le défilement interne de la table : après un
  défilement, un clic ouvre la mauvaise transaction.
- Page↑ / Page↓ affectent un index global à une sélection de page : la nouvelle page s'ouvre sur sa
  dernière ligne au lieu de la première.
- un brouillon dont toutes les lignes ont un compte mais aucun montant passe la validation ; aucun
  posting n'est produit et `rledger` accepte une transaction vide (reproduit), qui est donc écrite.
- `+` est intercepté avant le routage vers le champ actif : impossible de saisir « + » dans Libellé ou
  Tiers.
- `TextInput::move_forward` ne déplace jamais le curseur (`char_indices().next()` renvoie l'offset 0) :
  la flèche droite est inopérante.
- `TextInput::display_text` tronque la valeur à `max_width` **octets** : un accent à cheval sur la limite
  provoque `byte index is not a char boundary` (message de commit git, largeur 80).

## What Changes

- Les champs de borne du journal conservent le **texte saisi** ; le filtre ne s'applique que sur une
  valeur complète et valide, sans effacer la saisie ; le parsing des montants accepte la virgule
  décimale et les espaces de milliers.
- Les zones cliquables des lignes tiennent compte de `TableState::offset`.
- Page↑ / Page↓ placent la sélection sur la première ligne de la nouvelle page.
- Un brouillon sans aucun montant est refusé (« au moins un montant ») avant toute écriture.
- `+` n'est un raccourci que hors champ texte ; dans un champ, c'est un caractère comme un autre.
- `TextInput::move_forward` avance d'un caractère Unicode et la troncature d'affichage se fait sur une
  frontière de caractère, en colonnes.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `parcourir-journal` : « Filtres du journal » (texte conservé, parsing tolérant, invalide inactif),
  « Navigation clavier et molette » (clic après défilement), « Pagination du journal » (sélection en
  tête de page).
- `saisir-transaction` : « Validation de forme » (aucun montant saisi), nouveau requirement « Saisie au
  clavier dans les champs texte » (routage des caractères, flèche droite, troncature UTF-8).

## Impact

- **Crates touchées** : `household-gui` (`views/journal.rs`, `filters.rs`, `saisie.rs`,
  `views/saisie.rs`, `widgets/text_input.rs`, `viewmodel.rs` si les bornes deviennent du texte),
  tests `gui_tui.rs` / `journal.rs` / `saisie.rs`.
- **Format ledger** : aucun changement (la transaction vide disparaît, aucune écriture nouvelle).
- **Hors périmètre** : le montant de l'écran Épargne/Allocations (`views/epargne_allocations.rs:312`,
  virgule refusée, signe non contrôlé) relève de la capability `epargne-allocations` et demande son
  propre delta : il n'est pas inclus ici.
