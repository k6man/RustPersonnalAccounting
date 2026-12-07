# Tasks — couvrir le parcours Navigation

## 1. Marqueurs sur l'existant

- [ ] 1.1 `Écran unique à onglets/Changement d'écran` : second marqueur sur `touches_fonction_changent_d_ecran` (F4 → Budget dans la boucle F1..F7).
- [ ] 1.2 `Esc ne quitte jamais/Esc depuis le Journal` : marqueur sur `esc_retourne_au_tableau_de_bord_sans_quitter`.
- [ ] 1.3 `Flash de retour utilisateur/Succès` : marqueur sur `flash_succes_expire_apres_4_s`.
- [ ] 1.4 `Flash de retour utilisateur/Erreur` : marqueur sur `flash_erreur_ne_s_expire_pas`, complété par l'assertion qu'un message suivant remplace l'erreur et expire ensuite.

## 2. Tests manquants

- [ ] 2.1 `Filtrage des événements clavier/Press puis Release` : extraire `touche_appuyee(&Event) -> Option<KeyEvent>` de `App::run` sans changer le routage ; test Press → `Some`, Release et Repeat → `None`.
- [ ] 2.2 `Souris par zones enregistrées/Clic sur un onglet` : rendre l'app, prendre une zone `ActionClique::ChangerOnglet(n)` enregistrée, cliquer son centre → écran `n` actif ; clic hors zone → aucun changement.
- [ ] 2.3 `Affordance de test/Capture d'un écran` : `Onglet::depuis_env` pour les neuf noms et les alias (`graphes`, `epargne`, `tableau`), espaces/casse tolérés, `None` si inconnu ou absent.

## 3. Traçabilité et compteurs

- [ ] 3.1 Poser les 7 marqueurs `// spec: naviguer-application/…` sur les tests ci-dessus.
- [ ] 3.2 Régénérer `openspec/specs-tests-non-couverts.txt` (dette 20 → 13) et mettre les compteurs de `openspec/GAPS.md` à jour (250 · 237 · 13).
- [ ] 3.3 Vérifier qu'aucun marqueur ne pointe un scénario renommé.

## 4. Vérification finale

- [ ] 4.1 Lancer `just check` et vérifier qu'il est vert.
- [ ] 4.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive couvrir-naviguer-application` dans le dernier commit (tests, dette
  et GAPS ensemble), puis `openspec validate --all --strict`.
