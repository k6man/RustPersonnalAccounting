# Tasks — couvrir le parcours Budget

## 1. Marqueurs sur l'existant

- [ ] 1.1 `Grille postes × 12 mois/Directive datée en milieu de mois` : marqueur sur `directive_datee_en_milieu_de_mois_pro_rata`.
- [ ] 1.2 `Compatibilité Fava/Round-trip` : marqueur sur `set_cell_meme_valeur_fichier_octet_par_octet_identique` (vérifier qu'il couvre bien le no-op à valeur égale).
- [ ] 1.3 `Commentaires de lignes budgétaires/Commentaire non adjacent` : marqueur sur `separateur_vide_casse_le_rattachement`, renommé et étendu pour couvrir aussi le séparateur `#`.
- [ ] 1.4 `Rollover « cumul annuel »/Dépassement` : marqueur sur le test de report négatif, recentré sur le dépassement.

## 2. Tests manquants

- [ ] 2.1 `Calendrier sûr/Mois invalide` : `month_start(2026, 0)` et `month_start(2026, 13)` rendent `None`, un mois valide rend une date.
- [ ] 2.2 `Grille postes × 12 mois/Poste sans directive en vigueur` : budget à partir de mars → janvier et février à zéro, mars au montant.
- [ ] 2.3 `Grille postes × 12 mois/Réel avant le début d'effet` : budget au 15 mars, dépense le 5 mars et le 20 mars → réel de mars = seule la dépense du 20 (le test échoue si le filtre de début d'effet saute).
- [ ] 2.4 `Rollover « cumul annuel »/Mois sous le budget` : écart positif reporté au mois suivant.
- [ ] 2.5 `Commentaires de lignes budgétaires/Commentaire multi-lignes édité à la main` : deux lignes `;` contiguës lues jointes, puis `set_comment` n'en laisse qu'une.
- [ ] 2.6 `Budget d'épargne/Compte d'épargne budgété` : ligne `Assets:Eparne:LivretA` budgétée, intérêts crédités sur le compte comptés dans le réel.

## 3. Traçabilité et compteurs

- [ ] 3.1 Poser les 10 marqueurs `// spec: piloter-budget/…` sur les tests ci-dessus.
- [ ] 3.2 Régénérer `openspec/specs-tests-non-couverts.txt` (dette 30 → 20) et mettre les compteurs de `openspec/GAPS.md` à jour (250 · 230 · 20).
- [ ] 3.3 Vérifier qu'aucun marqueur ne pointe un scénario renommé.

## 4. Vérification finale

- [ ] 4.1 Lancer `just check` et vérifier qu'il est vert.
- [ ] 4.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive couvrir-piloter-budget` dans le dernier commit (tests, dette et
  GAPS ensemble), puis `openspec validate --all --strict`.
