# Spec Delta

## MODIFIED Requirements

### Requirement: État de l'écran Import

Le système SHALL rendre l'écran Import utilisable après tout résultat d'extraction ou d'écriture —
succès, refus ou échec — en quittant l'état de chargement et en affichant le motif dans le panneau de
l'écran ; la sélection de la preview MUST rester alignée sur les lignes affichées quel que soit le
défilement, et un import sans profil disponible MUST être refusé avec un message plutôt que laisser
l'écran en chargement.

#### Scenario: Refus d'extraction affiché

- **WHEN** l'extraction est refusée (moteur absent, relevé non reconnu, aucun profil)
- **THEN** l'onglet Import quitte l'état de chargement, affiche le motif et accepte un nouvel import sans passer par Échap

#### Scenario: Échec d'écriture affiché

- **WHEN** l'écriture des brouillons échoue
- **THEN** l'onglet Import quitte l'état de chargement, affiche le motif et conserve la preview

#### Scenario: Écriture réussie

- **WHEN** l'écriture des brouillons réussit
- **THEN** un retour sur l'onglet Import montre un écran prêt pour un nouvel import, jamais un chargement permanent ni le message « import annulé »

#### Scenario: Sélection stable après défilement

- **WHEN** l'utilisateur fait défiler la preview puis inclut, corrige ou ignore une ligne
- **THEN** l'action porte sur la ligne surlignée à l'écran

#### Scenario: Aucun profil disponible

- **WHEN** aucun profil n'est chargé et l'utilisateur choisit un relevé
- **THEN** l'import est refusé avec un message explicite et l'écran reste utilisable
