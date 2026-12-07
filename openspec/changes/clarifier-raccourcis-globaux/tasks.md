# Tasks — clarifier les raccourcis globaux

## 1. q universel

- [ ] 1.1 Ajouter `saisie_texte_active()` dans `App` (Saisie, `ChampGit::Message` seulement, filtre Journal, édition Budget, correction Import, édition Épargne) et traiter `q` après la modale, avant la délégation ; vérifier que les tests existants `q_quitte_et_ctrl_c_aussi`, `q_quitte_depuis_le_journal` et `q_dans_un_filtre_reste_du_texte` passent.
- [ ] 1.2 Supprimer le cas particulier `q` du bloc Journal et le `q` du bloc global final ; vérifier que `l` ouvre toujours le panneau et que `Esc` le ferme (`esc_ferme_le_panneau_ledger_depuis_le_journal`).

## 2. Scénarios et non-régressions

- [ ] 2.1 Marquer `q_quitte_depuis_le_journal` et `q_dans_un_filtre_reste_du_texte` avec `// spec: naviguer-application/q quitte depuis tout écran/...` ; vérifier `just verifier-specs`.
- [ ] 2.2 Ajouter `q_quitte_depuis_l_import` (correction fermée → `on_key` retourne `true`) et vérifier ce test seul.
- [ ] 2.3 Ajouter `q_quitte_depuis_l_epargne` (édition fermée → `on_key` retourne `true`) et le marquer `// spec: naviguer-application/q quitte depuis tout écran/q depuis Épargne`.
- [ ] 2.4 Ajouter `q_quitte_depuis_git_bouton_commit` (focus Commit → `true`) et `q_dans_le_message_git_reste_du_texte` (focus Message → `q` inséré, `false`) ; vérifier les deux tests seuls.
- [ ] 2.5 Ajouter un test « lettre tapée dans un champ » sur la Saisie (`q` inséré, pas de sortie) et le marquer `// spec: naviguer-application/Routage clavier par priorité/Lettre tapée dans un champ`.
- [ ] 2.6 Ajouter `r_et_l_sont_locaux_au_journal` (filtre rempli → `r` le réinitialise sans changement d'écran ; `l` ouvre le panneau) et le marquer `// spec: naviguer-application/Routage clavier par priorité/Commande locale prioritaire`.
- [ ] 2.7 Ajouter `n_depuis_le_tableau_de_bord_ouvre_la_saisie` (écran Saisie, brouillon vierge) et le marquer `// spec: naviguer-application/Routage clavier par priorité/Commande globale de repli`.
- [ ] 2.8 Vérifier que la dette ne grandit pas : après ajout des marqueurs, `just verifier-specs-dette` doit retirer les six entrées ajoutées avec la proposition, puis `just verifier-specs` doit être vert (retour à 82).

## 3. Documentation

- [ ] 3.1 Mettre à jour `AGENTS.md` (routing clavier) : `q`/Ctrl+C universels hors saisie de texte (sur Git, champ message seulement), `r/l/n` locaux prioritaires avec les exceptions Journal, Git, Import, Épargne ; vérifier la cohérence avec le delta de spec.
- [ ] 3.2 Vérifier que `README.md` n'a pas besoin de changer (raccourcis non documentés écran par écran) et consigner la décision dans le commit.

## 4. Vérification finale

- [ ] 4.1 Lancer `just check` et vérifier qu'il est vert (fmt, clippy, tests, `rledger check`, `openspec validate`, traçabilité).
- [ ] 4.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Faire relire le change avant d'implémenter.
- Archiver avec `openspec archive clarifier-raccourcis-globaux` dans le dernier commit, puis `openspec validate --all --strict`.
