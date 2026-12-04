# GAPS — écarts connus entre specs, code et documentation

Un écart listé ici est à traiter (change OpenSpec ou correctif), pas à ignorer.
Mis à jour le 2026-12-04.

## Ouverts

Aucun écart connu à cette date : chaque scénario du change `epargne-objectifs-allocation`
a un test commenté `// spec: …`, et `just check` est vert.

## Historique

- **2026-12-04 — saisie d'enveloppe sans effet** : sur un ledger dont `main.beancount` n'incluait
  pas `allocations_epargnes.beancount`, `write_allocation` écrivait la ligne mais le rechargement ne
  la lisait pas. L'include est désormais ajouté dans la même mutation atomique ; comportements
  tracés par le change `allocation-saisie-effective`.
- **2026-12-04 — montant saisi invisible** : la ligne d'édition d'une nouvelle enveloppe n'était
  rendue que tant que le nom était vide et disparaissait en phase montant (écriture correcte, aucun
  retour visuel). Rendue pendant les deux phases, test de rendu `epargne_allocations_new_montant_affiche`.
- **2026-12-04 — préremplissage concaténé** : le champ d'édition prérempli recevait la frappe en
  plus de l'ancienne valeur (« 1200 » + « 3000 ») ; la première frappe remplace désormais la valeur.

- **2026-12-04 — raccourci d'onglet** : `proposal.md`, `design.md` et la tâche 6.3 du change
  annonçaient Ctrl+8 / F8 ; l'application a neuf onglets (Ctrl+9 / F9). Delta de spec, README,
  proposal, design et tâches alignés sur le code.
- **2026-12-04 — include introuvable** : le delta `ouvrir-ledger` annonçait un échec fatal du
  chargement quand l'include `allocations_epargnes.beancount` est déclaré sans fichier. Rustledger
  renvoie en fait un ledger chargé mais invalide (erreur « not found ») : spec corrigée, test ajouté.
- **2026-12-04 — `parse_allocations`** : le montant était lu à l'index 2 des valeurs `custom`
  au lieu de 1 (rustledger 0.24), donc aucune directive n'était lue et les tests de parsing ne
  testaient rien. Corrigé, tests rendus significatifs.
- **2026-12-04 — suppression d'enveloppe** : la tâche 7.5 et le delta `consulter-tableau-de-bord`
  exigeaient une modale de confirmation, le code supprimait directement. Modale généralisée
  (transactions + enveloppes), test ajouté.
- **2026-12-04 — tests annoncés mais absents** : les tâches 7.2→7.6 et 8.1→8.3 citaient des tests
  `gui_tui` inexistants ; ils sont écrits (rendu, édition, création, suppression, clic, intégration,
  persistance, CRUD).
- **2026-12-04 — écritures du même jour** : à date égale, la première valeur gagnait (`>` sur
  `(date, nom)`), donc un montant zéro saisi le jour même restait sans effet. Corrigé (`>=`).
- **2026-12-04 — fins de fichier** : chaque écriture laissait des lignes vides en fin de
  `allocations_epargnes.beancount` ; contenu normalisé par le writer.
