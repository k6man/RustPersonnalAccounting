# Design — couvrir les écritures et l'import

## Context

Voir `proposal.md` — Why. Les specs existent déjà ; la seule lacune est la
traçabilité et, pour quelques cas, l'absence de test. Le dépôt exige un
marqueur `// spec: <capability>/<Requirement>/<Scenario>` par scénario et
interdit d'ajouter de la dette. Plusieurs tests proches existent mais ne sont
pas marqués.

## Goals / Non-Goals

**Goals :**

- Couvrir exactement les 13 scénarios listés, avec des tests qui échouent si
  le comportement spécifié casse.
- Marquer d'abord l'existant, pour ne pas réécrire un test qui couvre déjà le
  scénario.
- Faire passer la dette de 81 à 68.

**Non-Goals :**

- Aucune modification de comportement, de spec ou de format.
- Pas de couverture des 68 autres scénarios.
- Pas de refonte des helpers de test existants.

## Decisions

### 1. Audit « marquer d'abord », puis compléter

Pour chaque scénario, chercher un test dont les assertions correspondent au
THEN, pas seulement au thème. S'il existe, poser le marqueur et vérifier qu'il
échoue si l'on casse l'assertion (au moins par lecture). Sinon, écrire un test
minimal dans le fichier le plus proche du comportement.

Répartition attendue (à confirmer par l'audit) :

| Capability | Scénario | Point de départ |
|---|---|---|
| garantir-integrite-ecritures | Pré-vérification / Écriture introduisant une erreur | nouveau test writer avec un compte fermé |
| garantir-integrite-ecritures | Verrou / Écritures concurrentes | nouveau test de concurrence sur le verrou |
| saisir-transaction | Ligne d'équilibrage / Une ligne vide | `brouillon_valide_se_convertit_en_transaction_equilibree` |
| saisir-transaction | Mode édition / Enregistrer en édition | test App de la commande de modification |
| saisir-transaction | Montants et devises / Montant sans devise | `parse_montant_devises_et_virgule` |
| saisir-transaction | Refus conservant le brouillon / Compte fermé refusé | test App après `LoadOutcome::Refuse` |
| saisir-transaction | Tags et liens / Saisie de tags | `brouillon_valide_se_convertit_en_transaction_equilibree` |
| saisir-transaction | Validation / Brouillon déséquilibré | `brouillon_refuse_deux_lignes_elidees_et_desequilibre` |
| saisir-transaction | Validation / Ligne entièrement vide | nouveau test pur sur `Brouillon` |
| importer-releve | Doublons / Réimport du même relevé | `reimport_decoche_les_doublons` |
| importer-releve | Profil par défaut / Présent | `import_profil_defaut_bnp` |
| importer-releve | Profil par défaut / Absent | `import_profil_defaut_absent_fallback` |
| importer-releve | Profil par défaut / Aucun configuré | nouveau test (premier profil) |

Si un test marqué ne vérifie pas réellement le THEN, il est complété plutôt
que marqué : un marqueur faux est pire qu'une entrée de dette.

### 2. Tests neufs : niveau le plus bas possible

- Équilibrage, ligne vide, devise, tags : tests purs de `Brouillon`, sans I/O.
- Pré-vérification et verrou : tests `rpa-core/tests/writer.rs` sur un scratch.
- Mode édition et refus conservant le brouillon : test `App` (commande/mode et
  état du brouillon), pas un test de rendu.
- Profil par défaut : test d'état d'import (`charger_profils`) ; les deux tests
  existants de `gui_tui.rs` servent de modèles.

### 3. Concurrence : test déterministe, pas une course réelle

Pour « Écritures concurrentes », préférer un test qui tient le verrou puis
tente une écriture (refus/attente) à deux threads sans synchronisation, qui
serait instable en CI. Le THEN « le second attend le verrou ou échoue, sans
écriture concurrente » est vérifié par l'absence de corruption et le résultat
d'erreur explicite.

## Risks / Trade-offs

- **Marqueur posé sur un test trop faible** → l'audit compare les assertions
  au THEN ; en cas de doute, compléter le test.
- **Test de concurrence instable** → verrou tenu explicitement, pas de timing
  dépendant de l'ordonnanceur.
- **Un test révèle un bug** → ne pas modifier le comportement dans ce change :
  s'arrêter, documenter l'écart et ouvrir un correctif.

## Migration Plan

Aucune migration. Les tests et marqueurs sont seuls modifiés ; la liste de
dette est régénérée avec `just verifier-specs-dette` après couverture.
