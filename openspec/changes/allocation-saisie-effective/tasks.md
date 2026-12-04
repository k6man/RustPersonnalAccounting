# Tasks

> Correctifs déjà livrés (commits `1d5cbab`, `4628580`) : les tâches sont cochées avec la vérification
> réellement exécutée. Le change sert de trace ; l'archive reste à valider en relecture humaine.

## 1. Core — include manquant (household-core)

- [x] 1.1 `main_inclut_allocations` : détecter l'absence de `include "allocations_epargnes.beancount"` dans `main.beancount` — vérifier : `cargo test -p household-core write_allocation_ajoute_l_include_manquant` passe
- [x] 1.2 `ensure_include` : ajouter l'include après le dernier include existant, sans doublon ni réécriture quand il est déjà là — vérifier : même test (appel répété → un seul include)
- [x] 1.3 `write_allocation` : écrire fichier d'allocations **et** `main.beancount` via `edit_ledger_files` (mutation atomique, scratch + pré-validation + rename + verrou) — vérifier : `cargo test -p household-core allocations_writer` passe
- [x] 1.4 Test `write_allocation_ajoute_l_include_manquant` : include ajouté, snapshot rechargé exposant l'enveloppe écrite, pas de duplication au second appel — vérifier : test vert

## 2. GUI — rendu de la saisie (household-gui)

- [x] 2.1 La ligne d'édition d'une nouvelle enveloppe reste rendue pendant les deux phases (nom puis montant), avec le nom mémorisé dans le libellé — vérifier : `cargo test -p household-gui --test gui_tui epargne_allocations_new_montant_affiche` passe
- [x] 2.2 Le champ d'édition d'une enveloppe existante est prérempli et la première frappe remplace la valeur (`remplacer_au_premier_char`, remis à zéro par Échap, validation et nouvelle enveloppe) — vérifier : `cargo test -p household-gui --test gui_tui epargne_allocations_edit` passe
- [x] 2.3 Test `epargne_allocations_new_montant_affiche` : après validation du nom, chaque chiffre saisi est présent dans le buffer rendu (invite « Montant en € », valeur, nom) — vérifier : test vert, échoue sur le code d'avant

## 3. Parcours complet

- [x] 3.1 Test `ecriture_allocation_ajoute_l_include_et_devient_visible` (App + vrai worker) : `N`, nom, Entrée, montant, Entrée → flash, enveloppe affichée, include ajouté dans `main.beancount` — vérifier : `cargo test -p household-gui --lib ecriture_allocation_ajoute_l_include_et_devient_visible` passe
- [x] 3.2 Tests d'intégration indépendants du nombre exact d'enveloppes de l'exemple (valeurs de référence et écarts de comptage) — vérifier : `cargo test -p household-gui --test gui_tui epargne_integration epargne_crud` passe

## 4. Vérification et documentation

- [x] 4.1 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`) — vérifier : vert
- [x] 4.2 `openspec validate --all --strict` — vérifier : vert
- [x] 4.3 `openspec/GAPS.md` : historiser les trois écarts constatés et corrigés — vérifier : entrées ajoutées
- [x] 4.4 `README.md` : section « Épargne / Allocations » — préciser que l'include est ajouté à la première écriture quand il manque — vérifier : relecture de la phrase ajoutée

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result.
