# Tasks

## 1. Profils d'import utilisables sur l'exemple (B4)

- [x] 1.1 Ouvrir les cinq comptes cibles dans `examples/ledger/accounts.beancount` — vérifier :
      `cargo run -q -p rpa-core --bin rpa -- check examples/ledger/main.beancount`
- [x] 1.2 Test « chaque compte cible de `importers.toml` est ouvert dans l'exemple » — vérifier :
      test ciblé rouge avant 1.1, vert après

## 2. Doublons et changement de profil (M20)

- [x] 2.1 `marquer_doublons` : clé date + compte + montant + devise + libellé — vérifier : deux
      achats identiques le même jour ne sont pas doublons, un réimport l'est
- [x] 2.2 Changement de profil : vider preview, doublons, incluses et sélection, afficher le
      message — vérifier : test de vue (ancien profil + nouvelle preview impossible)

## 3. Édition fidèle des postings (M5)

- [x] 3.1 `depuis_ligne` conserve devise et suffixe prix/coût ; `vers_transaction` les rejoue —
      vérifier : `90 USD` reste `90 USD`, un prix `@` et un coût `{}` survivent à un
      enregistrement sans changement
- [x] 3.2 Noter dans `GAPS.md` que les métadonnées de posting restent hors périmètre d'édition

## 4. Chiffres justes (M16)

- [x] 4.1 Rapports : omettre la ligne du taux sans revenu — vérifier : test de buffer sans revenu
- [x] 4.2 Répartition : parts arrondies sommant à 100 (3 × 33,3 %) — vérifier : test unitaire
- [x] 4.3 Tableau de bord : solde prévisionnel `solde − max(reste, 0)` — vérifier : test de buffer
      avec dépassement (plus 1100 pour 1000 de solde)

## 5. Vérification

- [x] 5.1 Marqueurs `// spec:` posés sur les scénarios couverts, `just verifier-specs-dette`,
      `just check` vert, tâches cochées, `openspec archive corriger-exactitude-chiffres`
