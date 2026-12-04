# GAPS — écarts connus entre specs, code et documentation

Un écart listé ici est à traiter (change OpenSpec ou correctif), pas à ignorer.
Mis à jour le 2026-12-04.

## Ouverts

- **Écriture dans une année non incluse** : `main.beancount` inclut les mois **par année**
  (`transactions/AAAA/*.beancount`). Une écriture datée d'une année non incluse (premier import de
  janvier d'une nouvelle année) crée un fichier que le loader ne lit pas : elle n'est ni validée ni
  visible dans l'application, alors qu'elle a été annoncée comme réussie. À trancher par un change :
  ajouter l'include de l'année dans la même mutation (comme pour `allocations_epargnes.beancount`),
  ou refuser l'écriture avec un message explicite.
- **Traçabilité spec → test incomplète** : `openspec/specs/` compte 128 scénarios pour une
  trentaine de commentaires `// spec: …` (concentrés sur `epargne-allocations`) ; la règle
  « chaque scénario a un test » n'est donc pas vérifiable mécaniquement. Piste : une cible
  `just verifier-specs` qui échoue sur un scénario non couvert (change à ouvrir).

## Historique

- **2026-12-04 — écriture d'import non atomique** : `importer_ecrire` écrivait le relevé ligne par
  ligne ; une ligne refusée laissait les précédentes sur disque, alors que le ledger doit rester
  inchangé (`garantir-integrite-ecritures`, `importer-releve`). `append_transactions` ajoute le lot
  en une seule mutation (verrou, pré-vérification scratch, écritures atomiques, revalidation).
- **2026-12-04 — brouillons d'import non modifiables** : la spec annonçait des lignes à « accepter,
  corriger ou ignorer », l'écran écrivait tout le preview. Espace exclut la ligne sélectionnée,
  `e` corrige son libellé, `a` bascule tout ; une preview vidée par une écriture ne peut plus être
  réécrite par un second Entrée.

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
