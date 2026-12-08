# Proposition — couvrir le parcours Réglages de l'application

## Why

Il ne reste que deux scénarios sur 250, tous deux dans `regler-application`, et les deux comportements
existent déjà : `bascule_persiste_au_chemin_charge` bascule, persiste et relit le TOML, et
`fichier_absent_ou_corrompu_defauts` charge les défauts sur un TOML invalide. Ce qui manque n'est pas
le code mais la précision des tests : la bascule ne vérifie pas que le réglage est bien *dans* le
fichier (la seule relecture passerait aussi pour un cache mémoire), et le chargement d'un TOML
corrompu n'affirme jamais le drapeau `corrompu` — celui qui porte le diagnostic affiché par
l'application — ni le cas d'un fichier illisible autre qu'un TOML invalide (dossier, droits), qui
emprunte la seconde branche d'erreur. Ce lot vide la dette : 250 scénarios sur 250.

## What Changes

- `Contenu limité aux réglages/Bascule du rollover` : marqueur sur
  `bascule_persiste_au_chemin_charge` (`src/config.rs`), complété par la lecture du texte réellement
  écrit — la famille basculée apparaît sous `[rollover]` du TOML local, donc la persistance n'est pas
  un cache en mémoire.
- `Écriture atomique et démarrage tolérant/TOML corrompu` : marqueur sur
  `fichier_absent_ou_corrompu_defauts`, complété pour distinguer les trois cas :
  - fichier absent → valeurs par défaut, `corrompu` faux (rien à signaler) ;
  - TOML invalide → valeurs par défaut **et** `corrompu` vrai, seul support du diagnostic (le
    message stderr n'est pas capturable ; l'application le convertit en bandeau d'erreur au
    démarrage, `app.rs`) ;
  - chemin illisible qui n'est pas du TOML (un dossier) → même diagnostic : la seconde branche
    d'erreur d'E/S, jamais exercée par les tests actuels.
- Contrôles de morsure : `self.sauver()` retiré de `basculer_rollover` ; `corrompu: true` retiré tour
  à tour de la branche de parse et de la branche d'E/S.
- Régénérer `openspec/specs-tests-non-couverts.txt` : dette 2 → 0 (le fichier ne garde que son
  en-tête) et compteurs de `GAPS.md` à 250 · 250 · 0.
- Si un test nouveau révèle un comportement absent (le drapeau non posé sur une branche), le
  corriger dans ce même change et le consigner dans `GAPS.md`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : les deux scénarios décrivent du comportement déjà implémenté. D'où `skip_specs: true`.

## Impact

- `crates/rpa-gui/src/config.rs` : tests inline seulement (marqueurs, assertions sur le TOML écrit et
  sur `corrompu`, cas du dossier illisible). Aucune ligne de production touchée si les mutants
  attendus meurent.
- `openspec/specs-tests-non-couverts.txt` (liste vidée), `openspec/GAPS.md` (compteurs 248 · 2 →
  250 · 0 et entrée d'historique : la dette de traçabilité est soldée).
- Aucune I/O nouvelle en production : tout passe par `Config::charger_de` / `sauver_vers`, les
  variantes à chemin injecté déjà utilisées par les tests.
