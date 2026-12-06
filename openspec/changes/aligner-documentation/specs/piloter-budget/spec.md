# Spec Delta

## MODIFIED Requirements

### Requirement: Budget d'épargne
Le système SHALL permettre un budget sur les comptes `Assets:Epargne:*` destinataires du transfert
(seconde patte). Les intérêts crédités sur le même compte gonflent son réel ; aucune note
spécifique n'est affichée pour l'instant.

#### Scenario: Compte d'épargne budgété
- **WHEN** une ligne de grille porte sur `Assets:Epargne:LivretA`
- **THEN** la ligne est budgétée et son réel inclut les intérêts crédités
