#!/usr/bin/env python3
"""Traçabilité spec → test : chaque scénario de `openspec/specs/` doit être
couvert par un commentaire `// spec: <capability>/<Requirement>/<Scenario>`
posé au-dessus d'un test (convention d'AGENTS.md).

La dette de traçabilité est soldée (250 scénarios, 250 marqueurs) :
`openspec/specs-tests-non-couverts.txt` est figé à son en-tête. Le contrôle
échoue si :

- un scénario n'a aucun marqueur (nouvelle dette interdite) ;
- une entrée non-commentaire apparaît dans ce fichier de dette ;
- un marqueur ne correspond à aucun scénario (nom de scénario renommé).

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


def marqueurs() -> set[str]:
    """Clés référencées par un commentaire `// spec: …` dans `crates/`."""
    vus: set[str] = set()
    for chemin in sorted(CODE.rglob("*.rs")):
        for ligne in chemin.read_text(encoding="utf-8", errors="ignore").splitlines():
            trouve = MARQUEUR.match(ligne)
            if trouve:
                vus.add(normaliser(trouve.group(1)))
    return vus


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
    couverts = marqueurs()
    non_couverts = sorted(set(attendus) - couverts)
    dette = lire_dette()

    print(
        f"scénarios : {len(attendus)} · couverts : {len(attendus) - len(non_couverts)} "
        f"· sans marqueur : {len(non_couverts)}"
    )

    erreurs = False
    if non_couverts:
        afficher(
            "scénarios sans test (ajouter le commentaire // spec: … au-dessus du test)",
            non_couverts,
        )
        erreurs = True
    if dette:
        afficher(
            "entrées interdites dans openspec/specs-tests-non-couverts.txt "
            "(la dette est soldée — poser le marqueur // spec: … au lieu d'inscrire le scénario)",
            dette,
        )
        erreurs = True
    inconnus = sorted(couverts - set(attendus))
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
