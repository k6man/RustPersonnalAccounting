# Design: Interface GPUI par défaut

## Context

L'application actuelle (`rpa-gui` / `rpa-tui`) est un TUI ratatui avec une architecture en couches :
- `app.rs` : boucle d'événements, gestion d'état, routage clavier
- `views/` : 9 écrans (dashboard, journal, saisie, budget, etc.)
- `worker.rs` : thread de chargement via mpsc (Command/LoadOutcome)
- `viewmodel.rs` : calculs purs (UiData en Arc)
- `saisie.rs` : logique de formulaire

Les crates `rpa-core`, `rpa-budget`, `rpa-git` contiennent la logique métier et sont indépendants de l'UI.

## Goals / Non-Goals

**Goals:**
- Fournir une interface graphique native accessible aux non-utilisateurs du terminal
- Permettre l'ouverture simultanée de plusieurs vues (panels dockables, fenêtres séparées)
- Conserver le TUI existant via `--tui` pendant la transition
- Réutiliser le maximum de code existant (worker, viewmodel, logique métier)

**Non-Goals:**
- Réécrire la logique métier (rpa-core, rpa-budget, rpa-git restent inchangés)
- Migrer tous les écrans en une seule fois (migration progressive)
- Supprimer le TUI immédiatement

## Decisions

### 1. Structure du crate rpa-gui

**Décision:** Garder un seul crate `rpa-gui` avec deux modules UI :
- `ui/gpui/` : nouveau code GPUI
- `ui/tui/` : code ratatui existant (déplacé depuis la racine)

**Rationale:** Permet de conserver le TUI fonctionnellement tout en développant la GUI en parallèle. Évite la duplication de code métier.

**Alternatives considérées:**
- Nouveau crate `rpa-gui2` : trop de duplication, complique la maintenance
- Remplacement direct : perd le TUI de référence

### 2. Point d'entrée et flag --tui

**Décision:** Modifier `main.rs` pour parser `--tui` et router vers l'UI appropriée.

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let use_tui = args.iter().any(|a| a == "--tui");
    
    if use_tui {
        run_tui();  // code existant
    } else {
        run_gpui(); // nouveau code GPUI
    }
}
```

**Rationale:** Simplicité d'usage, rétrocompatibilité via `rpa-tui` comme alias.

### 3. Architecture GPUI

**Décision:** Suivre le pattern GPUI standard :
- `App` : entity principale contenant l'état global
- `View` : chaque écran est une view GPUI
- `Worker` : réutiliser le pattern mpsc existant pour le chargement asynchrone

**Structure proposé:**
```
crates/rpa-gui/src/
├── main.rs              # Point d'entrée avec routing --tui
├── ui/
│   ├── mod.rs
│   ├── gpui/
│   │   ├── mod.rs
│   │   ├── app.rs       # App GPUI principale
│   │   ├── views/       # Vues GPUI (dashboard, journal, etc.)
│   │   └── layout.rs    # Gestion des panels dockables
│   └── tui/             # Code TUI existant (déplacé)
├── worker.rs            # INCHANGÉ (réutilisé par les deux UIs)
├── viewmodel.rs         # INCHANGÉ (calculs purs)
├── saisie.rs            # INCHANGÉ (logique formulaire)
└── ...
```

**Rationale:** Séparation claire entre les deux UIs, réutilisation du code métier.

### 4. Gestion des panels dockables

**Décision:** Utiliser la bibliothèque `gpui` native pour les panels, avec une structure de layout customizable.

**Approche:**
- Layout par défaut : dashboard principal + panel latéral pour navigation
- Panels dockables redimensionnables à la souris
- Sauvegarde du layout dans `~/.config/RustPersonnalAccounting/layout.toml`

**Rationale:** GPUI fournit les primitives nécessaires, pas besoin d'une librairie externe.

### 5. Migration progressive

**Décision:** Migrer les écrans un par un, en commençant par le Tableau de bord.

**Ordre proposé:**
1. Tableau de bord (widgets interactifs)
2. Journal (table interactive)
3. Saisie (formulaire GPUI)
4. Budget, Rapports, Graphiques
5. Git, Import, Épargne

**Rationale:** Permet de valider l'approche sur un écran simple avant de migrer le reste.

## Risks / Trade-offs

- **GPUI pre-1.0** → API unstable, breaking changes possibles
  *Mitigation:* Épingler une version spécifique, documenter les workarounds

- **Double maintenance TUI/GUI** → deux codebases à maintenir temporairement
  *Mitigation:* Partager le maximum de code (worker, viewmodel, métier), migration progressive

- **Binaire plus lourd** → GPUI inclut un renderer GPU
  *Mitigation:* Acceptable pour une app de bureau, le TUI reste léger via `--tui`

- **Écosystème de widgets GPUI moins mature** → moins de widgets prêts à l'emploi
  *Mitigation:* Développer les widgets spécifiques au domaine comptable

- **Perte de fonctionnalités TUI** → certains raccourcis clavier ne sont pas nécessaires en GUI
  *Mitigation:* Conserver le TUI via `--tui` pour les users avancés
