# Spec Delta

## ADDED Requirements

### Requirement: Choix du fichier à importer

Le système SHALL proposer le choix du relevé dans un explorateur de fichiers intégré à l'écran
Import : navigation au clavier, dossier courant affiché, sans fenêtre native ni sortie du
terminal. Un dossier MUST être parcouru, jamais retenu comme relevé, et Échap MUST refermer
l'explorateur sans modifier l'import en cours.

#### Scenario: Sélection d'un relevé

- **WHEN** l'utilisateur ouvre l'explorateur de l'écran Import, sélectionne un fichier et appuie sur Entrée
- **THEN** ce fichier devient la source de l'import, l'explorateur se referme et l'extraction des transactions est demandée pour ce fichier

#### Scenario: Entrée sur un dossier

- **WHEN** la sélection porte sur un dossier et l'utilisateur appuie sur Entrée
- **THEN** l'explorateur descend dans ce dossier sans retenir de fichier source

#### Scenario: Annulation de l'explorateur

- **WHEN** l'utilisateur appuie sur Échap dans l'explorateur
- **THEN** aucun fichier n'est choisi, la preview et le message d'import restent inchangés
