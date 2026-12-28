# valider-et-versionner Specification

## Purpose
Vérifier que le ledger est valide et le sauvegarder dans git, depuis l'application ou en ligne de commande, sans jamais commiter un ledger invalide.

## Requirements

### Requirement: Commande check

Le système SHALL fournir `rpa check [<main.beancount>]` avec les codes de sortie 0 (aucune
erreur fatale), 1 (erreur fatale, y compris erreur de chargement) et 2 (usage). Les avertissements
MUST être affichés sans changer le code de sortie : seules les erreurs fatales rendent le ledger
invalide, comme pour `rledger check` et pour la pré-vérification du writer.

#### Scenario: Ledger valide

- **WHEN** `check` est lancé sur un ledger sans erreur
- **THEN** le code de sortie est 0

#### Scenario: Include manquant

- **WHEN** un include est absent
- **THEN** le code de sortie est 1

#### Scenario: Avertissements seuls

- **WHEN** le ledger ne contient que des avertissements (par exemple un compte fermé avec un solde résiduel)
- **THEN** les avertissements sont affichés et le code de sortie est 0

#### Scenario: Erreur fatale accompagnée d'avertissements

- **WHEN** le ledger contient au moins une erreur fatale et des avertissements
- **THEN** tous les diagnostics sont affichés et le code de sortie est 1

### Requirement: Commande balances

Le système SHALL fournir `rpa balances [<main>] [--date AAAA-MM-JJ]` affichant les soldes
par compte et devise à la date donnée (incluse), ou à la fin du ledger. La valeur de `--date` MUST
être l'argument suivant ; la forme collée `--date=…` MUST être refusée en code d'usage 2 avec un
message qui rappelle la forme attendue. Chemin et `--date` MUST être acceptés dans n'importe quel
ordre, et tout usage fautif MUST sortir en 2.

#### Scenario: Date invalide

- **WHEN** `--date` n'est pas une date valide
- **THEN** la commande échoue avec le code d'usage

#### Scenario: Date seule

- **WHEN** `balances --date 2026-01-01` est lancé sans chemin
- **THEN** le ledger est résolu par la chaîne habituelle et les soldes sont calculés à cette date

#### Scenario: Chemin puis date

- **WHEN** `balances <main.beancount> --date 2026-01-01` est lancé
- **THEN** les soldes du ledger donné sont calculés à cette date, comme pour l'ordre inverse

#### Scenario: Forme collée refusée

- **WHEN** `balances --date=2026-01-01` est lancé
- **THEN** la commande échoue avec le code d'usage et le message donne la forme `--date AAAA-MM-JJ`

#### Scenario: Valeur manquante

- **WHEN** `--date` est le dernier argument, sans valeur
- **THEN** la commande échoue avec le code d'usage et un message qui attend une date

### Requirement: Hook pre-commit

Le système SHALL fournir un hook `githooks/pre-commit` qui valide le ledger du dépôt courant
(`main.beancount` à la racine, ou `examples/ledger/main.beancount` dans le dépôt logiciel), via
`rledger` ou en repli `rpa`, et refuse le commit en cas d'erreur fatale. Les avertissements
seuls MUST NOT bloquer le commit.

#### Scenario: Commit invalide

- **WHEN** un commit contient un ledger avec une erreur fatale
- **THEN** le commit est refusé

#### Scenario: Hook partagé avec le dépôt du vrai ledger

- **WHEN** `just setup-ledger <dossier>` est exécuté
- **THEN** `core.hooksPath` du dépôt du ledger pointe vers `githooks/` du dépôt logiciel (chemin absolu)

#### Scenario: Avertissements seuls

- **WHEN** le ledger du commit ne contient que des avertissements de validation
- **THEN** le repli `rpa` sort en 0 et le commit est autorisé

### Requirement: Statut par fichier

Le système SHALL lister les fichiers modifiés avec leurs états (nouveau, modifié, supprimé, renommé,
en conflit, changement de type), index et arborescence cumulables, chemins relatifs à la racine. Un
renommage MUST apparaître comme une entrée unique avec son chemin d'origine. Un conflit MUST rester
visible et bloquer le commit tant qu'il n'est pas résolu ; un changement de type MUST être signalé
comme une modification.

#### Scenario: Fichier modifié et indexé

- **WHEN** un fichier est modifié puis indexé
- **THEN** ses états sont cumulés dans une seule entrée

#### Scenario: Fichier en conflit

- **WHEN** un fichier est en conflit de fusion
- **THEN** il apparaît dans le statut avec un état de conflit et le commit est refusé avec un motif explicite

#### Scenario: Changement de type

- **WHEN** un fichier est remplacé par un répertoire (ou l'inverse)
- **THEN** il apparaît comme modifié au lieu de disparaître du statut

#### Scenario: Renommage

- **WHEN** un fichier est renommé, que le renommage soit indexé ou non
- **THEN** une seule entrée « renommé » indique l'ancien et le nouveau chemin

#### Scenario: Statut affiché à l'écran

- **WHEN** l'écran Git est ouvert avec des fichiers modifiés
- **THEN** chaque fichier apparaît avec son état et son chemin relatif à la racine du dépôt

### Requirement: Commit validé

Le système SHALL, avant de commiter, recharger le ledger complet et refuser le commit s'il contient
une erreur fatale (les avertissements seuls ne bloquent pas), car libgit2 n'exécute pas le hook
pre-commit. Il SHALL indexer tout puis commiter. La validation, l'indexation et le commit MUST
s'exécuter sous le même verrou d'écriture que les writers du ledger, pour qu'aucune écriture
concurrente ne soit indexée sans validation.

#### Scenario: Ledger invalide

- **WHEN** l'utilisateur commite alors que le ledger a une erreur fatale
- **THEN** le commit est refusé et une erreur est affichée

#### Scenario: Ledger chargé mais invalide

- **WHEN** le ledger se charge sans erreur de chargement mais contient une erreur fatale de validation (par exemple une assertion de solde fausse)
- **THEN** le commit est refusé, le motif cite le code de l'erreur et aucun commit n'est créé

#### Scenario: Identité absente

- **WHEN** `user.name` ou `user.email` ne sont pas configurés
- **THEN** l'identité de repli « Comptabilité du foyer » / `ledger@local` est utilisée

#### Scenario: Conflit non résolu

- **WHEN** l'utilisateur tente de commiter alors que l'index contient un fichier en conflit
- **THEN** le commit est refusé avec un motif explicite et aucun commit n'est créé

#### Scenario: Avertissements seuls

- **WHEN** le ledger ne contient que des avertissements de validation
- **THEN** le commit est autorisé

### Requirement: Message suggéré

Le système SHALL suggérer `ledger: AAAA-MM — saisie/édition (N fichier(s))` d'après le mois des
fichiers `transactions/AAAA/MM.beancount` modifiés, une plage `AAAA-MM → AAAA-MM` si plusieurs mois,
un message « budgets » pour `budgets/`, et un message générique sinon. L'extraction MUST être robuste
aux noms non ASCII et le pluriel MUST être correct. Le message reste éditable : aucun commit
silencieux.

#### Scenario: Un seul mois

- **WHEN** seul `transactions/2026/04.beancount` est modifié
- **THEN** le message suggéré contient `2026-04`

#### Scenario: Plusieurs mois

- **WHEN** plusieurs mois sont modifiés
- **THEN** le message indique la plage du premier au dernier mois

#### Scenario: Nom de fichier non ASCII

- **WHEN** un fichier de `transactions/AAAA/` porte un nom non ASCII
- **THEN** la suggestion est produite sans panique

#### Scenario: Un seul fichier hors transactions

- **WHEN** seul `budgets/2026.beancount` est modifié
- **THEN** le message est `ledger: budgets — édition (1 fichier)` au singulier

### Requirement: Historique et résumé de diff

Le système SHALL fournir l'historique (du plus récent) filtrable par les chemins du ledger résolu
(`main.beancount`, `transactions/`, `budgets/`), sans chemin codé en dur, et un résumé du diff
(fichiers, insertions, suppressions) qui compte le contenu des fichiers non suivis et compte un
renommage pour un seul fichier. Un dépôt sans aucun commit MUST produire un historique vide et un
écran informatif, jamais une erreur.

#### Scenario: Dépôt introuvable

- **WHEN** aucun dépôt git n'englobe le ledger
- **THEN** l'écran Git est informatif (`disponible = false`) sans erreur fatale

#### Scenario: Ledger à la racine du dépôt

- **WHEN** le ledger résolu est un dépôt git avec `main.beancount` et `transactions/` à sa racine
- **THEN** l'historique liste les commits qui touchent ces chemins

#### Scenario: Dépôt sans commit

- **WHEN** le dépôt du ledger ne contient encore aucun commit
- **THEN** l'historique est vide et l'écran Git reste disponible sans message d'erreur

#### Scenario: Nouveau fichier mensuel non suivi

- **WHEN** un fichier `transactions/AAAA/MM.beancount` non suivi est présent dans l'arborescence
- **THEN** le résumé du diff compte ses insertions

#### Scenario: Renommage compté une fois

- **WHEN** un fichier est renommé entre HEAD et l'arborescence
- **THEN** le résumé du diff le compte comme un seul fichier, pas comme une suppression et un ajout

### Requirement: Séparation des dépôts
Le système MUST NOT créer de lien de versionnement entre le dépôt logiciel et le dépôt du vrai ledger.

#### Scenario: Écran Git
- **WHEN** l'écran Git est ouvert
- **THEN** il opère sur le dépôt du ledger résolu, pas sur le dépôt logiciel

### Requirement: Version du binaire

Le système SHALL fournir `--version` sur les binaires `rpa` et `rpa-tui`, affichant le
nom du binaire et la version du workspace puis sortant en 0, sans ledger ni terminal.

#### Scenario: Version affichée

- **WHEN** `rpa --version` est lancé
- **THEN** la sortie standard contient `rpa` suivi de la version du workspace et le code de sortie est 0

#### Scenario: Version de rpa-tui affichée

- **WHEN** `rpa-tui --version` est lancé
- **THEN** la sortie standard contient `rpa-tui` suivi de la version du workspace et le code de sortie est 0

#### Scenario: Aucun ledger requis

- **WHEN** `rpa --version` est lancé alors que le ledger résolu est introuvable
- **THEN** la version est affichée et le code de sortie est 0

#### Scenario: Aucun terminal requis

- **WHEN** `rpa-tui --version` est lancé
- **THEN** la version est affichée sans initialiser le terminal et le code de sortie est 0

#### Scenario: Argument en trop

- **WHEN** `rpa --version` est suivi d'un autre argument
- **THEN** la commande sort en 2 et affiche l'usage

#### Scenario: Argument en trop pour rpa-tui

- **WHEN** `rpa-tui --version` est suivi d'un autre argument
- **THEN** la commande sort en 2 et affiche un message d'erreur
