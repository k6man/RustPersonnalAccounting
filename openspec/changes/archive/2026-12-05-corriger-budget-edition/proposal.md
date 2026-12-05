# Proposal

## Why

La revue de code a confirmé six défauts de l'écran Budget et de son writer, dont deux qui
faussent silencieusement les montants écrits :

- **édition d'une ligne parente** : la grille agrège les enfants (`compare(..., true, ...)`), mais
  l'éditeur préremplit et écrit la valeur agrégée sur la directive du **parent** → au recalcul, le
  budget des enfants est compté deux fois (50 affiché, 50 saisi sur le parent, puis 70 affichés) ;
- **supersession** : l'éditeur envoie toujours le 1er du mois et la valeur **effective/proratisée**
  affichée ; le writer ne retrouve que la directive datée exactement du 1er. Éditer un mois couvert
  par une directive mi-mois réécrit le 1er avec la valeur proratisée, ce qui déplace la
  proratisation des mois suivants (230 € affichés deviennent 276,67 €) ;
- **devise ignorée** : `set_cell` ne compare que date + compte et `budget_directive` code `EUR` en
  dur ; avec deux directives même date/compte en devises différentes, la mauvaise ligne est
  réécrite et toute insertion est en EUR ;
- **include dupliqué** : `ensure_include` compare la ligne à l'octet près ; avec
  `include "budgets/*.beancount"` ou un commentaire de fin de ligne, un second include est ajouté,
  et le loader refuse l'écriture (`Duplicate filename parsed`, reproduit) ;
- **duplication d'année incomplète** : seules les directives *datées* de l'année source sont
  recopiées ; les budgets hérités de l'année précédente (en vigueur jusqu'en cours d'année) sont
  perdus, laissant janvier–juin de l'année cible à zéro ;
- **panic d'affichage** : sur une zone tableau très courte, `defilement + visibles - 1` calcule une
  soustraction `usize` avec `visibles == 0` (panic en debug).

## What Changes

- **Part propre d'un parent** : éditer la cellule d'un parent porte sur `agrégat − budgets des
  sous-postes` ; le champ est prérempli avec cette part propre, les budgets des enfants ne bougent
  pas et l'agrégat affiché est recalculé.
- **Édition d'un mois sans casser la proratisation** : l'édition vise la directive **en vigueur au
  1er** du mois.
  - Directive datée du 1er → son montant est réécrit sur place (intervalle conservé).
  - Aucune directive au 1er → une directive `monthly` est insérée au 1er, sans réécrire une
    directive antérieure (aucun effet rétroactif).
  - Directive datée après le 1er → le mois est signalé « mixte » ; l'édition ne touche jamais cette
    directive et l'écran indique que la saisie ne couvre que le début du mois.
  - Le champ est prérempli avec le **montant brut de la directive visée**, jamais avec la valeur
    proratisée affichée, pour qu'une validation sans changement laisse le fichier identique.
- **Devise** : l'édition cible `(date, compte, devise)` ; l'insertion reprend la devise de la ligne
  éditée, plus de `EUR` codé en dur ; deux lignes de même compte en devises différentes restent
  distinctes et identifiables à l'écran.
- **Include robuste** : un include est reconnu s'il existe à l'identique, avec un commentaire de fin
  de ligne, ou si un glob `budgets/*.beancount` couvre l'année ; jamais de doublon.
- **Duplication des budgets en vigueur** : la duplication matérialise, pour chaque
  (compte, devise), la directive en vigueur au 1er janvier (datée antérieurement) au 1er janvier de
  l'année cible, et recopie les directives datées de l'année source au même jour du mois de l'année
  cible. L'année cible doit être libre de toute directive budgétaire (`Conflict`).
- **Robustesse d'affichage** : aucune soustraction non bornée quand la fenêtre visible est plus
  courte que l'en-tête ; sélection et défilement restent bornés.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `piloter-budget` :
  - « Agrégation hiérarchique » : l'édition porte sur la part propre du parent.
  - « Modification d'une cellule » : cible la directive en vigueur au 1er, préremplissage brut,
    devise respectée, mois mixte signalé.
  - « Écriture d'une nouvelle année » : include reconnu y compris glob et commentaire, sans doublon.
  - « Duplication d'année » : budgets en vigueur (hérités compris) et garde au niveau de l'année
    cible.
  - Nouveau requirement « Affichage à fenêtre réduite » : pas de panic sur une zone trop courte.

## Impact

- **Crates touchées** : `household-budget` (`writer::set_cell` — signature étendue à la devise,
  `ensure_include`, `duplicate`), `household-gui` (`views::budget` pour la part propre, le
  préremplissage et l'avertissement « mois mixte », `worker`/`app` pour transporter la devise de la
  ligne), tests `writer_budget.rs`, `pure_budget.rs`, `budget_gui.rs`.
- **Format ledger** : inchangé (`custom "budget" Compte "interval" montant devise`).
- **Comportement visible** : éditer un parent ne double plus son budget ; éditer un mois sans
  changement laisse le fichier identique ; un mois à supersession affiche un avertissement ; les
  budgets non-EUR restent dans leur devise ; la première écriture d'une année budgétée fonctionne
  avec un glob d'include.
- **Données existantes** : aucun fichier budgétaire réécrit en masse ; les budgets déjà doublés par
  l'ancien comportement ne sont pas corrigés automatiquement (à vérifier à la main, hors périmètre).
