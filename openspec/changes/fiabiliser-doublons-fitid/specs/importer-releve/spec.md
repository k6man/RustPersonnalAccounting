## MODIFIED Requirements

### Requirement: Détection des doublons

Le système SHALL signaler tout brouillon dont la date, le montant, la devise et le libellé correspondent à une transaction existante du ledger. Un brouillon portant un lien OFX (FITID) MUST être jugé sur ce seul lien : doublon si le FITID existe déjà dans le ledger, jamais doublon sinon, même à libellé et montant identiques.

#### Scenario: Réimport du même relevé

- **WHEN** un relevé déjà importé est réimporté
- **THEN** les lignes déjà présentes sont marquées comme doublons et décochées par défaut

#### Scenario: Deux achats identiques le même jour

- **WHEN** deux transactions du même jour partagent le compte et le montant mais pas le libellé
- **THEN** aucune des deux n'est marquée comme doublon

#### Scenario: Libellé réécrit par la banque

- **WHEN** un relevé réimporté porte le même FITID qu'une transaction existante mais un libellé différent
- **THEN** le brouillon est marqué comme doublon et décoché par défaut

#### Scenario: Deux achats identiques avec des FITID distincts

- **WHEN** deux lignes du même relevé partagent date, compte, montant et libellé, portent des FITID différents, et qu'aucun des deux FITID n'existe dans le ledger
- **THEN** aucune des deux n'est marquée comme doublon
