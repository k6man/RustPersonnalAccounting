# Tasks — couvrir le parcours Tableau de bord

## 1. Marqueurs sur l'existant

- [ ] 1.1 `Soldes des comptes clés/Ledger d'exemple` : marqueur sur `soldes_et_patrimoine_du_tableau_de_bord` (`tests/viewmodel.rs`).
- [ ] 1.2 `Jauges de plafond à trois états/Seuil d'alerte` : marqueur sur `jauges_de_plafond_dans_le_vert`, complété par la borne exacte (90,0 % → alerte, 89,9 % → normal, 100 % pile → alerte).
- [ ] 1.3 `Budget vs réel du mois courant/Poste en dépassement` : marqueur sur `budget_du_mois_courant_present_et_trie`.

## 2. Tests manquants

- [ ] 2.1 `Jauges de plafond à trois états/Remplissage borné` : test unitaire de `EtatJauge::fraction` (au-delà du plafond → 1,0 ; solde nul → 0,0 ; plafond nul avec solde → 1,0) et état `Depassement` ; le rendu de la jauge dépassée affiche 100 %.
- [ ] 2.2 `Patrimoine net/Equity d'ouverture` : ledger synthétique (1 000 € d'actifs, −1 000 € en `Equity:Soldes-Ouverture`) → patrimoine net 1 000, Equity exclu.

## 3. Contrôle de morsure

- [ ] 3.1 Mutation de `fraction` (suppression du `clamp` à 1) → test Remplissage borné rouge.
- [ ] 3.2 Mutation de `est_actif_ou_passif` (Equity inclus) → test Equity d'ouverture rouge.
- [ ] 3.3 Mutation du seuil d'alerte (`>= 90 %` → `> 90 %`) → test Seuil d'alerte rouge.

## 4. Traçabilité et compteurs

- [ ] 4.1 Poser les 5 marqueurs `// spec: consulter-tableau-de-bord/…`.
- [ ] 4.2 Régénérer `openspec/specs-tests-non-couverts.txt` (dette 7 → 2) et mettre les compteurs de `openspec/GAPS.md` à jour (250 · 248 · 2).
- [ ] 4.3 Vérifier qu'aucun marqueur ne pointe un scénario renommé.

## 5. Vérification finale

- [ ] 5.1 Lancer `just check` et vérifier qu'il est vert.
- [ ] 5.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive couvrir-consulter-tableau-de-bord` dans le dernier commit (tests,
  dette et GAPS ensemble), puis `openspec validate --all --strict`.
