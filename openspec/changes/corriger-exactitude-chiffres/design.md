# Design — exactitude des chiffres et de l'édition

## Contexte

Quatre constats de la revue (M5, M16, M20, B4) portent sur des valeurs affichées ou écrites : aucun
ne bloque le chargement, tous passent la suite actuelle. Le change corrige le code et ajoute les
tests qui manquaient ; deux deltas de specs précisent le comportement attendu.

## Décisions

### D1 — Le plan de comptes d'exemple est la référence

Les profils d'import ne sont pas réécrits : les cinq comptes cibles manquants
(`Liabilities:CreditMutuel:Visa`, `Assets:Boursorama:Cheque`, `Assets:LCL:CompteCourant`,
`Assets:BNP:CompteCourant`, `Assets:Bank:Checking`) sont ouverts dans
`examples/ledger/accounts.beancount`, sans transaction. Un test compare chaque `account` de
`importers.toml` aux comptes ouverts de l'exemple : un profil qui cite un compte inexistant fait
échouer la CI.

### D2 — Doublons : clé complète

La clé devient (date, compte, montant, devise, libellé) sur les postings non nuls, au lieu de
(date, compte, montant). Deux achats identiques le même jour restent deux lignes distinctes ; un
réimport du même relevé reste décoché par défaut. La devise est lue sur
`IncompleteAmount::Complete`.

### D3 — Changer de profil invalide la preview

`←`/`→` sur l'écran Import vide preview, doublons, incluses et sélection, et affiche « profil
changé — relancez l'extraction ». Aucune écriture ne peut partir avec la preview de l'ancien profil.

### D4 — L'édition rejoue le posting tel quel

`LigneBrouillon` conserve le texte du montant (devise comprise) et un suffixe de prix/coût
(`@ …`, `{…}`) rejoué à l'écriture ; `vers_transaction` ne fabrique plus un montant EUR nu. Les
métadonnées de posting restent hors périmètre (elles ne sont pas éditables dans le formulaire) et
sont notées dans `GAPS.md`.

### D5 — Taux d'épargne omis

La ligne « Taux d'épargne » n'est rendue que si `taux_epargne()` renvoie `Some` ; sans revenu, la
synthèse affiche trois lignes au lieu de quatre.

### D6 — Parts arrondies au plus fort reste

Les pourcentages sont arrondis à l'entier puis ajustés (plus fort reste) pour sommer à 100. Les
barres gardent leur échelle actuelle.

### D7 — Solde prévisionnel

Seul le reste à dépenser positif est retiré du solde réel : `solde − max(reste, 0)`. Un dépassement
déjà consommé ne rend pas le solde prévisionnel supérieur au solde du compte.

## Risques

- `vers_transaction` est le chemin d'écriture des imports : les tests d'équilibre existants doivent
  rester verts, et un brouillon importé sans devise doit rester en EUR.
- Ajouter des comptes vides à l'exemple ne change aucun solde ; `rpa check` reste la garde.
