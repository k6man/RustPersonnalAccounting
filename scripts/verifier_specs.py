#!/usr/bin/env python3
"""Traçabilité spec → test : chaque scénario de `openspec/specs/` doit être
couvert par un commentaire `// spec: <capability>/<Requirement>/<Scenario>`
posé au-dessus d'un test (convention d'AGENTS.md).

Les scénarios encore sans marqueur sont une dette connue, listée dans
`openspec/specs-tests-non-couverts.txt`. Le contrôle échoue si :

- un scénario n'a aucun marqueur et n'est pas dans la dette (nouvelle dette) ;
- une entrée de la dette est désormais couverte, ou ne correspond à aucun
  scénario (dette obsolète à retirer) ;
- un marqueur ne correspond à aucun scénario (nom de scénario renommé).

Usage :
    python3 scripts/verifier_specs.py                 # contrôle (just verifier-specs)
    python3 scripts/verifier_specs.py --ecrire-dette   # réécrit la liste de dette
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

ENTETE_DETTE = """\
# Scénarios de `openspec/specs/` sans marqueur `// spec: …` — dette de
# traçabilité connue, vérifiée par `just verifier-specs` : la liste ne doit pas
# grandir, et chaque entrée corrigée doit en être retirée.
# Régénérer après ajout de marqueurs : python3 scripts/verifier_specs.py --ecrire-dette
"""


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


def lire_dette() -> set[str]:
    if not DETTE.exists():
        return set()
    return {
        normaliser(ligne)
        for ligne in DETTE.read_text(encoding="utf-8").splitlines()
        if ligne.strip() and not ligne.lstrip().startswith("#")
    }


def ecrire_dette(non_couverts: list[str]) -> None:
    lignes = ENTETE_DETTE.splitlines() + non_couverts
    DETTE.write_text("\n".join(lignes) + "\n", encoding="utf-8")


def afficher(titre: str, cles: list[str]) -> None:
    print(f"{titre} ({len(cles)}) :")
    for cle in cles:
        print(f"  - {cle}")


def main() -> int:
    attendus = scenarios()
    couverts = marqueurs()
    non_couverts = sorted(set(attendus) - couverts)

    if "--ecrire-dette" in sys.argv[1:]:
        ecrire_dette(non_couverts)
        print(
            f"dette écrite dans {DETTE.relative_to(RACINE)} : "
            f"{len(non_couverts)} scénario(s) sans marqueur sur {len(attendus)}"
        )
        return 0

    dette = lire_dette()
    nouvelles = [cle for cle in non_couverts if cle not in dette]
    perimees = sorted(dette & couverts)
    fantomes = sorted(dette - set(attendus))
    inconnus = sorted(couverts - set(attendus))

    print(
        f"scénarios : {len(attendus)} · couverts : {len(attendus) - len(non_couverts)} "
        f"· sans marqueur : {len(non_couverts)} (dette : {len(dette)})"
    )

    erreurs = False
    if nouvelles:
        afficher("nouveaux scénarios sans test (ajouter un marqueur // spec: …)", nouvelles)
        erreurs = True
    if perimees:
        afficher("dette obsolète (scénario désormais couvert — retirer de la liste)", perimees)
        erreurs = True
    if fantomes:
        afficher("dette fantôme (scénario absent des specs — retirer de la liste)", fantomes)
        erreurs = True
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
