# Design

## Context

L'application actuelle (`rpa-tui`) est un TUI ratatui plein écran avec un écran unique à onglets. L'architecture sépare :
- `worker.rs` : thread dédié pour le chargement/écriture du ledger (mpsc)
- `viewmodel.rs` : calculs purs (UiData en Arc)
- `views/` : présentation pure (widgets ratatui)

Ces trois couches sont actuellement dans la crate `rpa-gui`, couplées à ratatui/crossterm.

## Goals / Non-Goals

**Goals:**
- Extraire `worker` et `viewmodel` dans une crate commune `rpa-app` réutilisable par les deux UIs
- Créer un nouveau binaire `rpa-egui` avec une interface graphique egui
- Supporter le **multi-processus** : l'utilisateur peut lancer plusieurs instances de `rpa-egui` pour avoir plusieurs fenêtres indépendantes (2-5 fenêtres simultanées)
- Préserver l'existant `rpa-tui` sans régression
- Partager la logique métier (rpa-core, rpa-budget, rpa-git) entre les deux UIs

**Non-Goals:**
- Remplacer le TUI (il reste supporté)
- Réécrire la logique métier (elle est déjà dans des crates séparées)
- Migrer les specs de domaine existantes (elles décrivent le comportement, pas l'UI)
- Gestion d'état partagé entre processus (chaque instance est indépendante)

## Decisions

### 1. Crate commune `rpa-app`

**Choix** : Créer une nouvelle crate `rpa-app` contenant `worker.rs` et `viewmodel.rs`.

**Rationale** :
- `worker.rs` ne dépend pas de ratatui (utilise seulement mpsc + rustledger)
- `viewmodel.rs` ne dépend pas de ratatui (utilise rustledger, rust_decimal)
- Évite la duplication de code entre `rpa-tui` et `rpa-egui`
- Permet des tests partagés sur la logique métier

**Alternative considérée** : Mettre worker/viewmodel dans `rpa-core`. Rejeté car `rpa-core` est un wrapper rustledger de bas niveau, pas une couche applicative.

### 2. Deux binaires coexistants

**Choix** : `rpa-tui` (ratatui) et `rpa-egui` (egui/eframe) dans des crates séparées.

**Rationale** :
- Aucun risque sur l'existant
- Chaque UI peut évoluer indépendamment
- Distribution : les deux binaires sont livrés

**Alternative considérée** : Un seul binaire avec un flag `--gui`. Rejeté car complexifie le code et la distribution.

### 3. Architecture multi-processus

**Choix** : L'utilisateur lance N instances de `rpa-egui` (2-5) pour avoir N fenêtres indépendantes. Chaque instance charge le ledger au démarrage et se synchronise via un watcher de fichiers.

```
        ledger (main.beancount)
               │
       ┌───────┼───────┐
       │       │       │
   ┌───▼───┐ ┌─▼───┐ ┌─▼────┐
   │ rpa-  │ │rpa- │ │ rpa- │
   │ egui  │ │egui │ │ egui │
   │(Journal)│(Budget)│(Saisie)│
   └───┬───┘ └──┬──┘ └──┬───┘
       │       │       │
       └───────┼───────┘
               │
        🔒 Lock fichier (écritures sérialisées)
        👀 Watcher notify (reload auto)
```

**Rationale** :
- Simplicit : pas d'état partagé entre fenêtres, pas de gestion de focus
- Chaque processus est indépendant : un crash n'affecte pas les autres
- Réutilise les patterns existants (worker + watcher notify du TUI)
- L'utilisateur organise ses fenêtres comme il veut

**Alternative considérée** : Multi-fenêtres dans un seul processus egui. Rejeté car complexifie la gestion d'état et le focus.

### 4. Lock fichier pour les écritures

**Choix** : Chaque instance prend un lock fichier avant d'écrire dans le ledger, le libère après. Les écritures sont donc sérialisées entre processus.

**Rationale** :
- Évite les corruptions du ledger causées par des écritures concurrentes
- Simple à implémenter (fs2 ou fslock)
- Bloquant mais acceptable pour 2-5 instances

**Alternative considérée** : Optimistic concurrency (lire → modifier → vérifier version). Rejeté car plus complexe.

### 5. Synchronisation via watcher notify

**Choix** : Chaque instance utilise `notify` pour surveiller le ledger et se recharger automatiquement quand un autre processus (ou l'utilisateur) modifie les fichiers.

**Rationale** :
- Pattern déjà implémenté dans le TUI (worker.rs)
- Synchronisation temps réel entre instances
- Pas besoin de polling

### 6. Partage du viewmodel

**Choix** : Le `viewmodel.rs` est partagé entre les deux UIs. Chaque UI a ses propres `views/` pour le rendu.

```
rpa-app/viewmodel.rs  ← calculations pures (partagé)
         ├── rpa-gui/views/   ← rendu ratatui
         └── rpa-egui/views/  ← rendu egui
```

**Rationale** :
- Évite la duplication des calculs métier
- Les tests du viewmodel sont exécutés une seule fois
- Les vues sont purement presentationnelles

### 7. Dépendances egui

**Choix** : Ajouter `egui` + `eframe` aux workspace dependencies.

```toml
# Workspace Cargo.toml
[workspace.dependencies]
egui = "0.28"
eframe = { version = "0.28", default-features = false, features = ["glow"] }
fs2 = "0.4"  # ou fslock pour le lock fichier
```

**Rationale** :
- `eframe` avec feature `glow` pour un rendu OpenGL léger (pas wgpu())
- Version épinglée comme les autres deps GUI (ratatui 0.26)
- `fs2` pour le lock fichier multi-processus

### 8. Clic droit pour détacher un onglet

**Choix** : Dans l'application egui avec onglets, un **clic droit** sur un onglet lance un nouveau processus `rpa-egui` dédié à cet onglet via la variable d'environnement `COMPTA_ECRAN`. Un **clic gauche** change l'onglet actif dans la même fenêtre.

```
Processus principal (rpa-egui)
├── Clic GAUCHE sur onglet → change onglet local
└── Clic DROIT sur onglet  → spawn nouveau processus :
                            Command::new("rpa-egui")
                            .env("COMPTA_ECRAN", "<onglet>")
                            .spawn()
```

**Comportement** :
- Clic droit **toujours disponible**, même sur les instances déjà dédiées (récursif)
- Pas de feedback visuel lors du lancement du nouveau processus
- Chaque nouveau processus est indépendant

**Rationale** :
- Interaction intuitive : clic droit = "détacher" / "ouvrir dans une nouvelle fenêtre"
- Réutilise `COMPTA_ECRAN` déjà supporté par le TUI
- Pas de nouvelle interface CLI nécessaire
- Permet de construire une vue d'ensemble avec onglets, puis de détacher les écrans nécessaires

**Alternative considérée** : Flag CLI `--ecran <nom>`. Rejeté car `COMPTA_ECRAN` est déjà un pattern existant dans le projet.

### 9. Structure des vues egui

**Choix** : Mirroring de la structure `views/` de `rpa-gui`.

```
crates/rpa-egui/src/
├── main.rs          # point d'entrée eframe
├── app.rs           # état + boucle egui + lock fichier + watcher
└── views/
    ├── mod.rs
    ├── dashboard.rs
    ├── journal.rs
    ├── saisie.rs
    ├── budget.rs
    ├── rapports.rs
    ├── graphiques.rs
    ├── git.rs
    ├── import.rs
    └── epargne_allocations.rs
```

## Risks / Trade-offs

- **Risque** : Doublement de la maintenance des vues (ratatui + egui)
  → **Mitigation** : Le viewmodel est partagé, seules les vues de rendu sont dupliquées. Les vues sont simples (appel viewmodel + widgets).

- **Risque** : Poids des dépendances egui/eframe (~10 Mo vs <1 Mo pour ratatui)
  → **Mitigation** : Acceptable pour un GUI natif. Le TUI reste léger pour les usages terminal.

- **Risque** : Complexité des tests de rendu egui (pas de TestBackend équivalent)
  → **Mitigation** : egui a un système de test via `egui::Context` et `RawInput`. On peut tester le rendu en simulant des events.

- **Risque** : Conflits d'écriture entre processus malgré le lock
  → **Mitigation** : Le lock fichier garantit la sérialisation. En cas de contention, les écritures sont simplement bloquées jusqu'à libération du lock.

- **Risque** : Perte de données si un processus crash pendant une écriture
  → **Mitigation** : Les writers existants (`rpa-core`) utilisent déjà l'écriture atomique (tmp + rename), donc un crash ne corrompt pas le ledger.

- **Risque** : Synchronisation du watcher peut être lente
  → **Mitigation** : Le debounce existant (250 ms) est suffisant pour 2-5 instances.
