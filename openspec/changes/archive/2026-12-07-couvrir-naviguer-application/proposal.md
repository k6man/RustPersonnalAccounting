# Proposition — couvrir le parcours Navigation

## Why

`naviguer-application` concentre 7 des 20 scénarios encore sans marqueur, et c'est le socle de tous
les autres parcours : un écran qui ne s'ouvre pas, une touche comptée deux fois ou un clic qui rate
sa cible rendent le reste inutilisable. Quatre scénarios sont déjà tenus par des tests sans marqueur
(changement d'écran par F4, Esc depuis le Journal, succès et erreur du flash) ; trois n'ont pas de
test dédié (filtrage Press/Release, clic sur un onglet, `COMPTA_ECRAN`). Le flash d'erreur ne vérifie
pas non plus qu'un message suivant le remplace.

L'audit du code confirme que les comportements existent : `App::run` filtre `KeyEventKind::Press`,
`on_mouse` route par `zones_cliquables` jusqu'à `ActionClique::ChangerOnglet`, `Onglet::depuis_env`
résout les neuf noms, et `expire_flash` ne laisse expirer que les succès. Seul le filtre Press est
enfermé dans la boucle d'événements, donc intestable en l'état : le lot extrait une predicate pure
sans changer le routage. Aucun delta de spec n'est nécessaire.

## What Changes

- Poser les marqueurs sur les tests existants qui couvrent le scénario :
  - `Écran unique à onglets/Changement d'écran` — second marqueur sur
    `touches_fonction_changent_d_ecran`, dont la boucle F1..F7 vérifie F4 → Budget.
  - `Esc ne quitte jamais/Esc depuis le Journal` — `esc_retourne_au_tableau_de_bord_sans_quitter`,
    qui part déjà du Journal et vérifie que l'application reste ouverte.
  - `Flash de retour utilisateur/Succès` — `flash_succes_expire_apres_4_s` (mécanisme `notifier` +
    `expire_flash`, le chemin appelé par `LoadOutcome::Ecrit`).
  - `Flash de retour utilisateur/Erreur` — `flash_erreur_ne_s_expire_pas`, complété par l'assertion
    qu'un message suivant remplace l'erreur puis expire normalement.
- Écrire les tests manquants :
  - `Filtrage des événements clavier/Press puis Release` : extraire de `App::run` une predicate
    `touche_appuyee(&Event) -> Option<KeyEvent>` (comportement inchangé) ; Press rend la touche,
    Release et Repeat rendent `None`.
  - `Souris par zones enregistrées/Clic sur un onglet` : rendre l'app dans un `TestBackend`, prendre
    une zone `ActionClique::ChangerOnglet(n)` réellement enregistrée au rendu, envoyer un clic
    gauche en son centre et vérifier que l'écran `n` devient actif ; un clic hors zone ne change rien.
  - `Affordance de test/Capture d'un écran` : `Onglet::depuis_env` résout les neuf noms, les alias
    (`graphes`, `epargne`, `tableau`), tolère espaces et casse, et rend `None` sur un nom inconnu ou
    une variable absente. Le cas `aucun` reste traité dans `main`, inchangé.
- Régénérer `openspec/specs-tests-non-couverts.txt` : dette 20 → 13, et mettre les compteurs de
  `GAPS.md` à jour (250 · 237 · 13).
- Si un test nouveau échoue, le comportement spécifié est absent : corriger le code dans ce même
  change et le consigner dans `GAPS.md`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

Aucune : les sept scénarios décrivent un comportement déjà implémenté (specs issues du backfill).
Le seul refactor — predicate de filtrage extraite de `App::run` — ne change rien d'observable. D'où
`skip_specs: true`.

## Impact

- `crates/rpa-gui/src/app.rs` : predicate `touche_appuyee`, marqueurs Esc / flash / changement
  d'écran, test de clic réel sur un onglet et test `Onglet::depuis_env` ; renforcement du test
  d'erreur du flash.
- `openspec/specs-tests-non-couverts.txt`, `openspec/GAPS.md` (compteurs 230 · 20 → 237 · 13).
- Aucune spec modifiée, aucun format de fichier touché, aucune I/O nouvelle.
