# Spec Delta

## MODIFIED Requirements

### Requirement: Import de relevé
Le système SHALL transformer un relevé CSV ou OFX en brouillons de transactions proposés à
l'utilisateur, sans rien écrire avant validation explicite ; chaque brouillon MUST pouvoir être
accepté, corrigé (libellé et compte de contrepartie) ou ignoré.

#### Scenario: Relevé valide
- **WHEN** l'utilisateur importe un relevé
- **THEN** chaque ligne devient un brouillon à accepter, corriger ou ignorer

#### Scenario: Correction du compte de contrepartie
- **WHEN** l'utilisateur corrige le compte de contrepartie d'un brouillon puis confirme l'écriture
- **THEN** la transaction écrite porte le compte saisi et la ligne non corrigée conserve le compte proposé par le profil
