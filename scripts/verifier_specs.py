#!/usr/bin/env python3
"""Traçabilité spec → test : chaque scénario de `openspec/specs/` doit être
couvert par un commentaire `// spec: <capability>/<Requirement>/<Scenario>`
posé sur un test (convention d'AGENTS.md).

La dette de traçabilité est soldée (250 scénarios, 250 marqueurs) :
`openspec/specs-tests-non-couverts.txt` est figé à son en-tête. Le contrôle
échoue si :

- un scénario n'a aucun marqueur (nouvelle dette interdite) ;
- un marqueur n'annote pas un test réel : posé devant une fonction sans
  `#[test]` (ou devant un `mod`, qui n'annote aucune fonction), ou devant un
  test `#[ignore]` que la CI ne lance jamais ;
- une entrée non-commentaire apparaît dans ce fichier de dette ;
- un marqueur ne correspond à aucun scénario (nom de scénario renommé).

Un marqueur est rattaché à sa fonction, pas à la ligne suivante : il peut être
posé au-dessus de `#[test]`, entre l'attribut et `fn`, ou au fil du corps du
test — les trois formes existent dans le dépôt.

Usage :
    python3 scripts/verifier_specs.py     # contrôle (just verifier-specs)
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
SPECS = RACINE / "openspec" / "specs"
CHANGES = RACINE / "openspec" / "changes"
CODE = RACINE / "crates"
DETTE = RACINE / "openspec" / "specs-tests-non-couverts.txt"

REQUIREMENT = re.compile(r"^###\s+Requirement:\s*(.+?)\s*$")
SCENARIO = re.compile(r"^####\s+Scenario:\s*(.+?)\s*$")
MARQUEUR = re.compile(r"^\s*//\s*spec:\s*(.+?)\s*$")

# Rust : ce qui distingue un test d'une fonction ordinaire.
TEST = re.compile(r"^\s*#\[(?:[A-Za-z_]\w*::)*test\b")
IGNORE = re.compile(r"^\s*#\[ignore\b")
ATTRIBUT = re.compile(r"^\s*#!?\[")
FONCTION = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:async\s+)?(?:const\s+)?"
    r"(?:unsafe\s+)?(?:extern\s+(?:\"[^\"]*\"|C)\s+)?fn\b"
)

USAGE = "usage : python3 scripts/verifier_specs.py"


def normaliser(texte: str) -> str:
    """Espaces compactés et apostrophes typographiques ramenées à `'`."""
    return " ".join(texte.replace("\u2019", "'").replace("\u00a0", " ").split())


def _scenarios_de(chemins: list[Path]) -> list[str]:
    cles: list[str] = []
    for chemin in chemins:
        capability = chemin.parent.name
        requirement: str | None = None
        for ligne in chemin.read_text(encoding="utf-8").splitlines():
            trouve = REQUIREMENT.match(ligne)
            if trouve:
                requirement = normaliser(trouve.group(1))
                continue
            trouve = SCENARIO.match(ligne)
            if trouve and requirement:
                cles.append(f"{capability}/{requirement}/{normaliser(trouve.group(1))}")
    return cles


def scenarios() -> list[str]:
    """Clés `<capability>/<Requirement>/<Scenario>` des specs, plus celles des
    deltas de changes en cours (le test peut précéder l'archive)."""
    cles = _scenarios_de(sorted(SPECS.glob("*/spec.md")))
    cles += _scenarios_de(sorted(CHANGES.glob("*/specs/*/spec.md")))
    return sorted(set(cles))


def _bloc(lignes: list[str], depart: int, pas: int) -> tuple[list[str], int | None]:
    """Attributs rencontrés en parcourant blancs et commentaires depuis `depart`,
    et index de la première ligne de code (None si on sort du fichier)."""
    attributs: list[str] = []
    j = depart
    while 0 <= j < len(lignes):
        depouille = lignes[j].strip()
        if not depouille or depouille.startswith("//"):
            j += pas
            continue
        if ATTRIBUT.match(lignes[j]):
            attributs.append(depouille)
            j += pas
            continue
        return attributs, j
    return attributs, None


def _dans_le_corps(lignes: list[str], i: int, fonction: int) -> bool:
    """Le marqueur en ligne `i` court-il dans le corps de `fonction` ?

    Approximation volontairement simple : la signature ouvre un bloc et aucun
    `}` de même indentation ne le referme avant le marqueur (les accolades d'un
    corps sont plus indentées que sa signature). C'est ce qui distingue un
    marqueur posé au fil d'un test (forme fréquente du dépôt) d'un marqueur posé
    devant la fonction suivante, après la fin d'un test.
    """
    signature = lignes[fonction]
    if not signature.rstrip().endswith("{"):
        return False
    marge = len(signature) - len(signature.lstrip())
    return not any(
        lignes[j].strip() == "}" and len(lignes[j]) - len(lignes[j].lstrip()) <= marge
        for j in range(fonction + 1, i)
    )


def _attributs_de_la_fonction(lignes: list[str], i: int) -> list[str]:
    """Attributs de la fonction que le marqueur en ligne `i` annote.

    Deux positions possibles : dans le corps d'une fonction (la plus proche
    au-dessus), ou devant la fonction suivante (au-dessus de ses attributs ou
    entre eux et `fn`). Un marqueur posé devant un `mod` ou un autre élément
    n'annote aucune fonction.
    """
    au_dessus = next((j for j in range(i - 1, -1, -1) if FONCTION.match(lignes[j])), None)
    if au_dessus is not None and _dans_le_corps(lignes, i, au_dessus):
        cible = au_dessus
    else:
        _, dessous = _bloc(lignes, i + 1, +1)
        if dessous is None or not FONCTION.match(lignes[dessous]):
            return []
        cible = dessous
    attributs, _ = _bloc(lignes, cible - 1, -1)
    return attributs


def _verdict(lignes: list[str], i: int) -> str:
    """`test`, `ignore` ou `aucun` pour le marqueur en ligne `i`."""
    attributs = _attributs_de_la_fonction(lignes, i)
    if any(IGNORE.match(a) for a in attributs):
        return "ignore"
    if any(TEST.match(a) for a in attributs):
        return "test"
    return "aucun"


def marqueurs() -> tuple[set[str], set[str], list[str], list[str]]:
    """(clés attachées à un `#[test]`, toutes les clés vues, marqueurs refusés
    situés `crates/…/f.rs:12 → clé` : sur un test `#[ignore]`, et sans test).

    Toutes les clés vues servent à repérer un scénario renommé, même si son
    marqueur ne couvre rien.
    """
    couverts: set[str] = set()
    vues: set[str] = set()
    ignores: list[str] = []
    sans_test: list[str] = []
    for chemin in sorted(CODE.rglob("*.rs")):
        lignes = chemin.read_text(encoding="utf-8", errors="ignore").splitlines()
        relatif = chemin.relative_to(CODE.parent).as_posix()
        for i, ligne in enumerate(lignes):
            trouve = MARQUEUR.match(ligne)
            if not trouve:
                continue
            cle = normaliser(trouve.group(1))
            vues.add(cle)
            verdict = _verdict(lignes, i)
            if verdict == "test":
                couverts.add(cle)
            else:
                situe = f"{relatif}:{i + 1} → {cle}"
                (ignores if verdict == "ignore" else sans_test).append(situe)
    return couverts, vues, ignores, sans_test


def lire_dette() -> list[str]:
    """Entrées du fichier de dette — interdites depuis le gel (en-tête seul)."""
    if not DETTE.exists():
        # Fichier supprimé : plus aucune entrée à refuser, et le contrôle n'en
        # dépend pas — un scénario sans marqueur échoue de toute façon. Rien à
        # signaler.
        return []
    return [
        normaliser(ligne)
        for ligne in DETTE.read_text(encoding="utf-8").splitlines()
        if ligne.strip() and not ligne.lstrip().startswith("#")
    ]


def afficher(titre: str, cles: list[str]) -> None:
    print(f"{titre} ({len(cles)}) :")
    for cle in cles:
        print(f"  - {cle}")


def main() -> int:
    if len(sys.argv) > 1:
        print(
            f"argument inconnu : {' '.join(sys.argv[1:])}\n{USAGE}",
            file=sys.stderr,
        )
        return 2

    attendus = scenarios()
    couverts, vues, ignores, sans_test = marqueurs()
    non_couverts = sorted(set(attendus) - couverts)
    dette = lire_dette()

    print(
        f"scénarios : {len(attendus)} · couverts : {len(attendus) - len(non_couverts)} "
        f"· sans marqueur : {len(non_couverts)}"
    )

    erreurs = False
    if non_couverts:
        afficher(
            "scénarios sans test (ajouter le commentaire // spec: … sur le test)",
            non_couverts,
        )
        erreurs = True
    if sans_test:
        afficher(
            "marqueurs // spec: … sans `#[test]` (le marqueur n'annote pas un test : "
            "le poser sur la fonction de test)",
            sans_test,
        )
        erreurs = True
    if ignores:
        afficher(
            "marqueurs // spec: … sur un test `#[ignore]` (jamais lancé : retirer "
            "`#[ignore]` ou le marqueur)",
            ignores,
        )
        erreurs = True
    if dette:
        afficher(
            "entrées interdites dans openspec/specs-tests-non-couverts.txt "
            "(la dette est soldée — poser le marqueur // spec: … au lieu d'inscrire le scénario)",
            dette,
        )
        erreurs = True
    inconnus = sorted(vues - set(attendus))
    if inconnus:
        afficher("marqueurs // spec: … sans scénario correspondant", inconnus)
        erreurs = True

    if erreurs:
        print("\nTraçabilité spec → test : ÉCHEC")
        return 1
    print("Traçabilité spec → test : OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
