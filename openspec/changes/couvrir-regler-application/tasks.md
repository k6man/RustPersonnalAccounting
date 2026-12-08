# Tasks — couvrir le parcours Réglages de l'application

## 1. Bascule du rollover

- [ ] 1.1 Poser `// spec: regler-application/Contenu limité aux réglages/Bascule du rollover` sur `bascule_persiste_au_chemin_charge`.
- [ ] 1.2 Lire le TOML écrit et vérifier que la famille figure sous `[rollover]` (persistance réelle, pas un cache mémoire), puis que la seconde bascule écrit `false` ou retire la clé selon la sérialisation.

## 2. TOML corrompu

- [ ] 2.1 Poser `// spec: regler-application/Écriture atomique et démarrage tolérant/TOML corrompu` sur `fichier_absent_ou_corrompu_defauts`.
- [ ] 2.2 Fichier absent : valeurs par défaut et `corrompu` faux.
- [ ] 2.3 TOML invalide : valeurs par défaut (`rollover` vide, `chemin_ledger` et `profil_import_defaut` absents) et `corrompu` vrai.
- [ ] 2.4 Chemin illisible non-TOML (un dossier) : `corrompu` vrai — seconde branche d'E/S.

## 3. Contrôle de morsure

- [ ] 3.1 Retirer `self.sauver()` de `basculer_rollover` → test de bascule rouge.
- [ ] 3.2 Retirer `corrompu: true` de la branche de parse → test TOML invalide rouge.
- [ ] 3.3 Retirer `corrompu: true` de la branche d'E/S → test du dossier illisible rouge.
- [ ] 3.4 Restaurer les sauvegardes et vérifier l'identité (`cmp`).

## 4. Traçabilité et compteurs

- [ ] 4.1 Régénérer `openspec/specs-tests-non-couverts.txt` : dette 2 → 0 (en-tête seul).
- [ ] 4.2 Mettre `openspec/GAPS.md` à jour : compteurs 250 · 250 · 0 et entrée d'historique datée.

## 5. Vérification finale

- [ ] 5.1 Lancer `just check` et vérifier qu'il est vert (dont `verifier-specs` à dette nulle).
- [ ] 5.2 Lancer `openspec validate --all --strict` et vérifier zéro erreur.

## Workflow follow-up

- Archiver avec `openspec archive couvrir-regler-application` dans le dernier commit (tests, dette et
  GAPS ensemble), puis `openspec validate --all --strict`.
