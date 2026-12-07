# Design — débloquer l'import livré

## Context

`rledger extract --help` confirme que les replis par défaut sont
`Expenses:Unknown` / `Income:Unknown`, et que `--use-merchant-dict` remplace ces
replis par les comptes du dictionnaire intégré. Le dictionnaire de la version
épinglée 0.25 contient 27 comptes distincts.

Le plan de comptes livré ne contient ni les deux comptes `Unknown`, ni aucun des
27 comptes du dictionnaire. La preview d'import est donc produite, mais
`ImporterEcrire` refuse l'écriture pour compte non ouvert.

## Goals / Non-Goals

**Goals :**

- Rendre les neuf profils livrés utilisables sans configuration de test.
- Conserver la catégorisation par dictionnaire marchand.
- Faire échouer un test si un compte cible, un repli ou un compte du
  dictionnaire n'est pas ouvert.
- Laisser `eprouver-import-reel` débloqué après l'archivage.

**Non-Goals :**

- Aucun changement du worker, du writer ou du parseur.
- Aucun compte `Expenses:Unknown` / `Income:Unknown` ajouté.
- Aucune désactivation de `use_merchant_dict`.
- Aucune fixture ni test de bout en bout dans ce change : ils appartiennent à
  `eprouver-import-reel`.
- Aucune nouvelle exigence ni nouveau scénario ; la dette reste à 68.

## Decisions

### 1. Replis explicites vers des comptes français existants

Chaque profil reçoit :

```toml
default_expense = "Expenses:Divers"
default_income = "Income:Autres"
```

Ces comptes sont déjà ouverts. Les profils ne dépendent donc plus des défauts
anglais du moteur. L'option a été vérifiée acceptée par `rledger` 0.25 pour les
profils CSV et OFX via une copie temporaire de `importers.toml` et
`rledger extract --list-importers`.

Les neuf profils sont concernés, y compris les trois OFX : le repli s'applique
aussi aux opérations OFX non catégorisées.

### 2. Ouvrir les 27 comptes du dictionnaire, sans le désactiver

Les six profils CSV gardent `use_merchant_dict = true`. Les comptes produits par
`rledger` 0.25 sont ouverts dans une section « Comptes techniques du dictionnaire
marchand rledger 0.25 » de `accounts.beancount` :

```text
Expenses:Dining:Coffee
Expenses:Dining:Delivery
Expenses:Dining:FastFood
Expenses:Entertainment
Expenses:Entertainment:Games
Expenses:Groceries
Expenses:Health:Fitness
Expenses:Health:Pharmacy
Expenses:Shopping
Expenses:Shopping:Amazon
Expenses:Shopping:Electronics
Expenses:Shopping:Home
Expenses:Subscriptions:Amazon
Expenses:Subscriptions:Apple
Expenses:Subscriptions:Software
Expenses:Subscriptions:Streaming
Expenses:Transfers:PayPal
Expenses:Transfers:Venmo
Expenses:Transfers:Zelle
Expenses:Transport:Fuel
Expenses:Transport:Parking
Expenses:Transport:Rideshare
Expenses:Transport:Tolls
Expenses:Travel
Expenses:Travel:Lodging
Expenses:Utilities:Internet
Expenses:Utilities:Phone
```

Pourquoi ne pas plutôt désactiver le dictionnaire : ce serait retirer une
fonctionnalité livrée pour contourner un problème de plan de comptes. Les noms
anglais sont imposés par le dictionnaire ; ils restent des comptes techniques
d'import, sans remplacer les comptes français du foyer.

Le commentaire de section et le README du ledger indiquent que la liste est
liée à `rledger` 0.25 et doit être réauditée à chaque mise à jour du binaire.

### 3. Test de cohérence étendu

Le test `profils_import_ciblent_des_comptes_ouverts` conserve son marqueur de
scénario. Il vérifie en plus :

- que chaque profil déclare les deux replis ;
- que `Expenses:Divers` et `Income:Autres` sont ouverts ;
- que les 27 comptes du dictionnaire sont ouverts.

La liste des 27 est une constante de test documentée. Le test échoue si un
compte manque ou si un profil perd ses replis.

### 4. Test d'extraction minimal

Un test de `crates/rpa-core/tests/importer.rs` exécute `rledger extract` sur un
CSV synthétique avec le profil `generic-euro-csv` :

- `Boulangerie du coin` ne correspond à aucun marchand et produit
  `Expenses:Divers` ;
- `NETFLIX` correspond au dictionnaire et produit
  `Expenses:Subscriptions:Streaming` ;
- les deux comptes figurent parmi les comptes ouverts de
  `examples/ledger/main.beancount`.

Le test vérifie donc le comportement réel du moteur, pas seulement la lecture du
TOML. Si `rledger` est absent, il l'annonce et s'arrête, comme le test existant.

### 5. Spécification alignée

Le delta modifie l'exigence existante « Profils d'import cohérents avec le plan
de comptes d'exemple ». Aucun scénario n'est ajouté : le scénario « Profils
livrés » couvre désormais les trois catégories de comptes.

## Risks / Trade-offs

- **27 comptes techniques dans le plan** → ils sont regroupés, commentés et
  limités aux catégories du dictionnaire ; le plan français reste la référence
  pour la saisie et le budget.
- **Liste liée à `rledger` 0.25** → version épinglée, commentaire et README ;
  toute montée de version doit réauditer le dictionnaire.
- **Catégorisation marchande encore imparfaite** → hors périmètre ; le correctif
  garantit seulement que les comptes produits sont ouverts.
- **Un test de bout en bout révèle un autre écart** → `eprouver-import-reel`
  s'arrête et ouvre un correctif séparé, sans modifier le comportement ici.

## Migration Plan

Aucune migration de données. Les nouvelles ouvertures sont antées au 2024-01-01
et n'affectent pas les transactions existantes. Après implémentation,
`eprouver-import-reel` peut être repris puis archivé séparément. La dette reste à
68.
