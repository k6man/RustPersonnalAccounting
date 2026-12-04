# Tasks

## 1. Core — Parsing et calculs allocations (household-core)

- [x] 1.1 Créer `household-core/src/allocations.rs` avec `parse_allocations`, `compute_epargne_disponible`, `compute_epargne_bloquee`, struct `AllocationsView` — vérifier : `cargo test -p household-core allocations` passe
- [x] 1.2 Ajouter tests unitaires pour parsing (fichier présent/absent, enveloppes multiples, dernière valeur fait foi, montant zéro) — vérifier : `cargo test -p household-core allocations::tests` passe
- [x] 1.3 Ajouter tests pour calculs (dispo exclut Bloque:*, bloqué somme Bloque:*, alloué/non-alloué) — vérifier : `cargo test -p household-core allocations::tests` passe
- [x] 1.4 Exporter `AllocationsView` et fonctions publiques dans `household-core/src/lib.rs` — vérifier : `cargo build -p household-core` passe

## 2. Core — Writer allocations (household-core)

- [x] 2.1 Créer `household-core/src/allocations_writer.rs` avec `write_allocation(ledger_path, nom, montant)` et `remove_allocation(ledger_path, nom)` — vérifier : `cargo test -p household-core allocations_writer` passe
- [x] 2.2 Implémenter scratch + validation rustledger + rename atomique + verrou `.write.lock` (réutiliser helpers existants) — vérifier : `cargo test -p household-core allocations_writer::tests` passe
- [x] 2.3 Tests d'intégration writer : append nouvelle enveloppe, mise à jour existante, suppression physique, tri (date, nom), échec pré-validation — vérifier : `cargo test -p household-core allocations_writer::tests` passe
- [x] 2.4 Exporter les writers dans `household-core/src/lib.rs` — vérifier : `cargo build -p household-core` passe

## 3. Core — Intégration Snapshot et résolution ledger (household-core)

- [x] 3.1 Modifier `Snapshot::load` / résolution pour inclure `allocations_epargnes.beancount` si présent (include dans main.beancount) — vérifier : `cargo test -p household-core snapshot` passe
- [x] 3.2 Exposer les comptes `Assets:Epargne:Bloque:*` dans la liste des comptes (métadonnées, plafonds) — vérifier : `cargo test -p household-core accounts` passe
- [x] 3.3 Ajouter `AllocationsView` dans le chargement worker (nouvelle commande `LoadAllocations`) — vérifier : `cargo test -p household-core worker` passe

## 4. Ledger d'exemple — Comptes et fichier allocations

- [x] 4.1 Ajouter dans `examples/ledger/accounts.beancount` : `Assets:Epargne:Bloque:PEE` et `Assets:Epargne:Bloque:AssuranceVie` — vérifier : `rledger check examples/ledger/main.beancount` passe
- [x] 4.2 Créer `examples/ledger/allocations_epargnes.beancount` avec 4 enveloppes exemple (Vacances 2400, Auto 1200, Travaux 6250, EtudesEnfants 0) — vérifier : `rledger check examples/ledger/main.beancount` passe
- [x] 4.3 Ajouter `include "allocations_epargnes.beancount"` dans `examples/ledger/main.beancount` — vérifier : `rledger check examples/ledger/main.beancount` passe
- [x] 4.4 Mettre à jour `examples/ledger/transactions/` si besoin pour soldes cohérents — vérifier : `cargo test -p household-core golden` passe

## 5. GUI — Worker et commandes (household-gui)

- [x] 5.1 Ajouter variantes `LoadAllocations`, `WriteAllocation(String, Decimal)`, `RemoveAllocation(String)` à l'enum `Command` dans `worker.rs` — vérifier : `cargo build -p household-gui` passe
- [x] 5.2 Implémenter handlers dans `worker.rs` : appelent `household-core` allocations + writer, renvoient `LoadOutcome::Allocations(AllocationsView)` — vérifier : `cargo test -p household-gui worker` passe
- [x] 5.3 Ajouter `LoadOutcome::Allocations` variant — vérifier : `cargo build -p household-gui` passe

## 6. GUI — Viewmodel et Onglet (household-gui)

- [x] 6.1 Étendre `Onglet` enum : ajouter `EpargneAllocations = 7` (après `Regler = 6`) — vérifier : `cargo build -p household-gui` passe
- [x] 6.2 Étendre `UiData` dans `viewmodel.rs` : `allocations: Option<AllocationsView>`, `epargne_bloquee: Decimal` — vérifier : `cargo build -p household-gui` passe
- [x] 6.3 Modifier `App::run` routing clavier : Ctrl+8 / F8 → `Onglet::EpargneAllocations`, barre d'onglets 8e bouton — vérifier : `cargo test -p household-gui gui_tui` onglets passe
- [x] 6.4 Mettre à jour `zones_cliquables` rendu pour inclure l'onglet 8 — vérifier : `cargo test -p household-gui gui_tui` souris passe

## 7. GUI — Vue Épargne Allocations (household-gui)

- [x] 7.1 Créer `household-gui/src/views/epargne_allocations.rs` avec `render_epargne_allocations` — vérifier : `cargo build -p household-gui` passe
- [x] 7.2 Implémenter affichage : épargne dispo, tableau enveloppes (nom, montant, %), total alloué, non alloué (rouge si négatif), épargne bloquée — vérifier : `cargo test -p household-gui gui_tui epargne_allocations_render` passe
- [x] 7.3 Implémenter édition inline : Entrée → `TextInput` montant, validation → `WriteAllocation`, Échap → annule — vérifier : `cargo test -p household-gui gui_tui epargne_allocations_edit` passe
- [x] 7.4 Implémenter création enveloppe : touche N → ligne vide en édition, saisie nom+montant → `WriteAllocation` — vérifier : `cargo test -p household-gui gui_tui epargne_allocations_new` passe
- [x] 7.5 Implémenter suppression enveloppe : Suppr → modale confirmation → `RemoveAllocation` — vérifier : `cargo test -p household-gui gui_tui epargne_allocations_delete` passe
- [x] 7.6 Enregistrer zones cliquables (lignes enveloppes, boutons N/Suppr) pour souris — vérifier : `cargo test -p household-gui gui_tui epargne_allocations_click` passe

## 8. Tests d'intégration complets

- [x] 8.1 Test TUI complet : charger ledger exemple → onglet Épargne Allocations → vérifier affichage cohérent (dispo = LivretA+LDD, bloqué = PEE+AssuranceVie, enveloppes 4) — vérifier : `cargo test -p household-gui gui_tui epargne_integration` passe
- [x] 8.2 Test modification enveloppe persistée : modifier Vacances 2400→3000 → recharger (watchers) → vérifier nouvelle valeur — vérifier : `cargo test -p household-gui gui_tui epargne_persist` passe
- [x] 8.3 Test création/suppression enveloppe persistée — vérifier : `cargo test -p household-gui gui_tui epargne_crud` passe
- [x] 8.4 Test `just check` complet (fmt, clippy, tests workspace, rledger check) — vérifier : `just check` vert

## 9. Documentation et nettoyage

- [x] 9.1 Mettre à jour `README.md` si nouvelle section "Épargne / Allocations" utile — vérifier : `cargo doc --no-deps` passe
- [x] 9.2 Vérifier `openspec validate --all --strict` passe — vérifier : commande OK

## Dette de test restante

- [ ] Couvrir le scénario `garantir-integrite-ecritures` / « Verrou concurrent » : l'attente ou
      l'échec sous verrou `.write.lock` n'est pas testé (dépend du timing).
- [ ] Couvrir le rechargement automatique (watcher `notify`) après écriture d'une allocation :
      la persistance est vérifiée par un rechargement explicite, pas par le watcher.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result.