# Notes de reprise — Change interface-gpui

Date : 2026-12-29
Branche : `feature/gpui`

## État actuel

### Fait ✅
- gpui-kit 1.2 installé comme seule dépendance GUI
- Dashboard GPUI complet (soldes, jauges, patrimoine, budget, courbe)
- Navigation par onglets TabBar fonctionnelle
- Journal migré (table GPUI)
- Tests unitaires dashboard (4 tests)
- Script capture-screenshot.sh
- Documentation gpui-kit dans docs/gpui-kit/

### Bloqué ⚠️
**Input GPUI non interactifs (écran Saisie)**
- Les `Input` de gpui-kit 1.2.0 ne reçoivent pas le focus clavier
- Symptonme : curseur I-beam au survol (cliquable) mais pas de focus
- FocusHandle + track_focus ajouté sans effet
- Code identique à l'exemple officiel settings.rs de gpui-kit
- **Hypothèses** :
  - Bug gpui-kit 1.2.0
  - Problème de configuration Root window
  - API focus différente de ce qui est documenté

## Prochaines étapes

1. **Investiguer le blocage Input** :
   - Chercher des issues known sur gpui-kit 1.2.0
   - Tester avec une version différente de gpui-kit
   -Checker les exemples focus_trap de gpui-kit
   - Essayer sans Form/Field (déjà fait, pas mieux)

2. **Si Input résolu** :
   - Terminer la migration Saisie (4.2)
   - Continuer avec Budget (4.3), Rapports (4.4), etc.

3. **Si Input non résolu** :
   - Envisager une alternative (widgets custom avec focus manuel)
   - Ou reporter la phase 4 et finaliser avec Dashboard + Journal uniquement

## Commandes utiles

```sh
# Builder
cargo build -p rpa-gui

# Tester TUI (fonctionne)
./target/debug/rpa-tui --tui

# Tester GPUI (dashboard + journal OK, saisie bloquée)
./target/debug/rpa-tui

# Screenshots GPUI
./scripts/capture-screenshot.sh test.png
```

## Fichiers clés

- `crates/rpa-gui/src/main.rs` : point d'entrée, run_gpui()
- `crates/rpa-gui/src/ui/gpui/views/main.rs` : MainView avec TabBar
- `crates/rpa-gui/src/ui/gpui/views/dashboard.rs` : DashboardView
- `crates/rpa-gui/src/ui/gpui/views/journal.rs` : JournalView
- `crates/rpa-gui/src/ui/gpui/views/saisie.rs` : SaisieView (BLOQUÉ)
- `docs/gpui-kit/` : guides gpui-kit
