# Design — ouvrir les replis OFX

## Context

La configuration de `rledger` 0.25 documente `default_expense` dans les options
CSV. Les profils OFX acceptent la clé au chargement, mais le moteur OFX ne
l'applique pas : il poste toujours `Expenses:Unknown` pour une dépense et
`Income:Unknown` pour un revenu.

La sortie observée sur les trois fixtures est identique sur ce point :

```text
  Assets:BNP:CompteCourant  -12.58 EUR
  Expenses:Unknown
```

Aucun des deux comptes n'est ouvert. Le writer refuse donc l'écriture.

## Goals / Non-Goals

**Goals :**

- Rendre les trois profils OFX écrivables dans le ledger d'exemple.
- Garder les profils livrés inchangés.
- Faire échouer un test si les replis OFX ne sont pas ouverts.
- Débloquer les tests E2E OFX d'`eprouver-import-reel`.

**Non-Goals :**

- Aucun changement du moteur `rledger`, du worker ou du writer.
- Aucune réactivation ou modification du dictionnaire marchand OFX.
- Aucune catégorisation automatique des opérations OFX.
- Aucune nouvelle exigence ni nouveau scénario.

## Decisions

### 1. Ouvrir les comptes hardcodés

Ajouter dans `accounts.beancount` :

```text
2024-01-01 open Expenses:Unknown
2024-01-01 open Income:Unknown
```

Ces comptes sont techniques et imposés par le moteur OFX. Ils sont regroupés
avec un commentaire qui les distingue des comptes français du foyer et des
comptes du dictionnaire marchand CSV.

Pourquoi ne pas configurer OFX : `default_expense`/`default_income` sont des
options CSV ; le moteur OFX ne les lit pas. Les mappings et le dictionnaire
marchand ne s'appliquent pas non plus à ce type de profil. Ouvrir les comptes
produits est donc la correction minimale sans modifier `rledger`.

### 2. Assertions

Le test `profils_import_ciblent_des_comptes_ouverts` vérifie en plus
`Expenses:Unknown` et `Income:Unknown`.

Le test d'extraction existant est étendu à une fixture OFX : il vérifie que la
contrepartie produite est `Expenses:Unknown` et qu'elle est ouverte. Les six CSV
continuent de vérifier `Expenses:Divers` et la catégorie marchande.

### 3. Effet sur les autres changes

Après archivage, `eprouver-import-reel` peut exécuter ses tests E2E OFX. Aucun
changement de spec n'est nécessaire : l'exigence actuelle sur les profils
livrés couvre déjà les replis effectifs.

## Risks / Trade-offs

- **Deux comptes anglais génériques** → imposés par le moteur OFX, commentés
  comme techniques ; ils ne remplacent pas les comptes français.
- **Comptes non catégorisés** → l'import OFX reste sans catégorisation
  automatique ; c'est le comportement actuel de `rledger` 0.25, pas une
  régression.
- **Liste liée à la version** → commentaire et README rappellent la dépendance
  à `rledger` 0.25.

## Migration Plan

Aucune migration. Les ouvertures sont antées au 2024-01-01 et n'affectent pas
les transactions existantes. Après archivage, `eprouver-import-reel` reprend.
