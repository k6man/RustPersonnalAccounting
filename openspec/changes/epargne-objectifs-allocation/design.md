# Design

## Context

Voir `proposal.md` — Why. L'architecture actuelle :
- `household-core` : wrapper rustledger (`Snapshot::load`), writers transactionnels (`append_transaction`, `replace_transaction`, `remove_transaction`, `monthly_file`), binaire `household-cli`.
- `household-budget` : logique pure budget (grille, rollover, duplication, writer budget).
- `household-gui` : TUI ratatui, worker thread (mpsc `Command`/`LoadOutcome`), vues pures, viewmodel `UiData` en `Arc`, onglets `Onglet::TOUS` (7 actuels), raccourcis Ctrl+1..7 / F1..F7.
- Ledger exemple : `examples/ledger/main.beancount` avec includes globs, budgets dans `budgets/AAAA.beancount`.
- Comptes épargne actuels : `Assets:Epargne:LivretA`, `Assets:Epargne:LDD` (plafonds en metadata `ceiling:`).

## Goals / Non-Goals

**Goals:**
- Nouveau fichier `allocations_epargnes.beancount` (custom "allocation") lu/écrit via `household-core`.
- Nouvel onglet TUI "Épargne / Allocations" (index 7 → Ctrl+8/F8).
- Comptes `Assets:Epargne:Bloque:*` dans le plan de comptes exemple.
- Calculs : dispo (LivretA+LDD), alloué (Σ enveloppes), non alloué (dispo−alloué), bloqué (Σ Bloque:*).
- Writers atomiques pour allocations (même schéma scratch/validate/rename/lock).
- Enveloppes dynamiques (création/suppression/édition inline).

**Non-Goals:**
- Intégration avec le budget mensuel (`piloter-budget`) — pas de rollover, pas de grille 12 mois.
- Intérêts sur enveloppes — ce sont des vues sur l'épargne dispo, pas des comptes distincts.
- Alertes seuils sur enveloppes — juste affichage % et non-alloué négatif.
- Migration automatique des ledgers existants — l'utilisateur ajoute l'include manuellement.

## Decisions

### 1. Structure du fichier allocations_epargnes.beancount
**Choix** : Une directive par ligne, format `DATE custom "allocation" "NOM" MONTANT DEVISE`, triées par (date, nom). La dernière occurrence par nom fait foi.

**Rationale** :
- Compatible beancount (directive custom standard).
- Historique git naturel (chaque changement = nouvelle ligne datée).
- Parsing simple : on lit tout, on garde le dernier par nom.
- Tri stable pour diffs git propres.

**Alternatives** :
- Une seule ligne par enveloppe (écrasement) — perd l'historique.
- Fichier TOML/JSON à part — casse l'unicité du ledger beancount, pas versionné avec.

### 2. Localisation du fichier
**Choix** : `allocations_epargnes.beancount` à la racine du ledger (même niveau que `main.beancount`), inclu via `include "allocations_epargnes.beancount"`.

**Rationale** :
- Cohérent avec `budgets/AAAA.beancount` (fichier par an) mais ici un seul fichier multi-années (historique daté).
- Simple à inclure, pas de logique de nommage par année.

### 3. Parsing dans household-core
**Choix** : Nouveau module `allocations.rs` dans `household-core/src/` exposant :
- `parse_allocations(snapshot: &Snapshot) -> BTreeMap<String, Decimal>` — dernière valeur par nom.
- `compute_epargne_disponible(snapshot: &Snapshot) -> Decimal` — somme soldes `Assets:Epargne:*` sauf `Assets:Epargne:Bloque:*`.
- `compute_epargne_bloquee(snapshot: &Snapshot) -> Decimal` — somme soldes `Assets:Epargne:Bloque:*`.
- Struct `AllocationsView { enveloppes: BTreeMap<String, Decimal>, dispo: Decimal, bloqué: Decimal }` avec `total_alloue()`, `non_alloue()`.

**Rationale** : Logique pure, testable sans GUI, réutilisable par CLI et TUI.

### 4. Writer allocations dans household-core
**Choix** : Nouvelles fonctions dans `household-core/src/writer.rs` (ou module dédié `allocations_writer.rs`) :
- `write_allocation(ledger_path, nom, montant) -> Result<()>` — append ligne datée aujourd'hui.
- `remove_allocation(ledger_path, nom) -> Result<()>` — réécriture complète sans l'enveloppe.
- Les deux : copie scratch → mutation → validation rustledger → rename atomique + verrou `.write.lock`.

**Rationale** : Réutilise le schéma existant (`append_transaction` etc.), cohérent avec `household-budget::writer::set_cell`.

### 5. Intégration TUI — Nouvel onglet
**Choix** :
- Ajouter `EpargneAllocations` à l'enum `Onglet` (index 7, après `Regler` index 6).
- Raccourcis : Ctrl+8 / F8 (suivit la logique Ctrl+1..7 / F1..F7).
- Barre d'onglets : ajoute le 8e bouton cliquable.
- `App::run` : routing clavier étendu pour index 7.
- Worker : nouvelles commandes `LoadAllocations` / `WriteAllocation` / `RemoveAllocation` → `LoadOutcome::Allocations(AllocationsView)`.

**Rationale** : Suit le pattern existant (worker thread pour tout I/O, viewmodel partagé, vues pures).

### 6. Viewmodel
**Choix** : Étendre `UiData` (dans `viewmodel.rs`) avec :
```rust
pub allocations: Option<AllocationsView>,  // None = pas encore chargé
pub epargne_bloquee: Decimal,              // pour affichage rapide dans dashboard aussi
```
Calculs faits dans le worker à partir du `Snapshot`, envoyés via `LoadOutcome`.

**Rationale** : `UiData` en `Arc` partagé, déjà utilisé par toutes les vues. Worker fait le lourd.

### 7. Vue `views/epargne_allocations.rs`
**Choix** : Nouvelle vue pure (fn `render_epargne_allocations`) avec :
- Zone haute : "Épargne disponible : X €" + "Épargne bloquée : Y €".
- Tableau enveloppes : colonnes [Nom, Montant, % alloué] + ligne "Total alloué", "Non alloué".
- Zone basse : raccourcis [Entrée: modifier, N: nouvelle, Suppr: supprimer, Échap: retour].
- Zones cliquables enregistrées pour souris (lignes enveloppes + boutons actions).
- Mode édition inline : `champ_actif = Some(EnveloppeEdit { nom, index })`, `TextInput` ratatui.

**Rationale** : Cohérent avec `views/saisie.rs` (édition inline) et `views/budget.rs` (tableau).

### 8. Plan de comptes exemple
**Choix** : Ajouter dans `examples/ledger/accounts.beancount` :
```
2024-01-01 open Assets:Epargne:Bloque:PEE
2024-01-01 open Assets:Epargne:Bloque:AssuranceVie
```
Et créer `examples/ledger/allocations_epargnes.beancount` vide (ou avec 4 enveloppes exemple).

**Rationale** : Données de recette pour tests et CI. L'utilisateur réel a son propre ledger.

## Risks / Trade-offs

| Risque | Mitigation |
|--------|------------|
| Fichier allocations_epargnes absent → include cassé | `ouvrir-ledger` spec : include absent = OK, fichier absent = erreur fatale (standard). L'utilisateur crée le fichier ou retire l'include. |
| Enveloppe supprimée mais lignes historiques restent | Writer `remove_allocation` réécrit tout le fichier sans l'enveloppe. Option "garde historique" possible plus tard. |
| Non-alloué négatif non géré dans dashboard | Affichage rouge + message "Dépassement enveloppes" ; pas de blocage. |
| Concurrence écriture allocations + budget | Même verrou `.write.lock` global → sérialisation. |
| Tri allocations instable (même date, noms différents) | Tri secondaire par nom (alphabétique) → déterministe. |
| Utilisateur supprime include allocations à la main | Rechargement watcher détecte → `LoadOutcome::Allocations` avec enveloppes vides. |

## Migration Plan

1. Code : implémenter modules core + writer + TUI (tasks.md).
2. Ledger exemple : ajouter comptes Bloque:* + fichier allocations_epargnes.beancount + include dans main.beancount.
3. Tests : `just check` (fmt, clippy, tests, rledger check).
4. Utilisateur réel : ajoute `include "allocations_epargnes.beancount"` dans son `main.beancount`, crée le fichier, ouvre l'appli → onglet dispo.
5. Rollback : supprimer l'include et le fichier → l'appli revient à l'état avant (spec: allocations absent = OK).

## Open Questions

- Faut-il un champ `devise` par enveloppe ou forcer EUR ? (Actuellement tout est EUR dans le ledger exemple — on force EUR pour simplifier.)
- Afficher le % de l'enveloppe par rapport à l'épargne dispo ou au total alloué ? (Spec dit % du total alloué — plus lisible.)
- Raccourci "N" pour nouvelle enveloppe — conflit possible avec saisie texte ? (Géré par `champ_actif` : si édition en cours, N = lettre ; sinon action.)