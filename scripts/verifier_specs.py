#!/usr/bin/env python3
"""Traçabilité spec → test : chaque scénario de `openspec/specs/` doit être
couvert par un commentaire `// spec: <capability>/<Requirement>/<Scenario>`
posé sur un test (convention d'AGENTS.md).

La dette de traçabilité est soldée (250 scénarios, 250 marqueurs) :
`openspec/specs-tests-non-couverts.txt` est figé à son en-tête. Le contrôle
échoue si :

- un scénario n'a aucun marqueur (nouvelle dette interdite) ;
- un marqueur n'annote pas un test réel : posé devant une fonction sans
  `#[test]` (ou devant un `mod`, qui n'annote aucune fonction), sur un test
  `#[ignore]` que la CI ne lance jamais, ou sur un test désactivé par
  `#[cfg(any())]` ;
- une entrée non-commentaire apparaît dans ce fichier de dette ;
- un marqueur ne correspond à aucun scénario (nom de scénario renommé).

Un marqueur est rattaché à sa fonction, pas à la ligne suivante : il peut être
posé au-dessus de `#[test]`, entre l'attribut et `fn`, ou au fil du corps du
test — les trois formes existent dans le dépôt. Sa portée se lit à
l'indentation, que rustfmt garantit (`cargo fmt --check` la contrôle) : on
remonte jusqu'à la première ligne moins indentée que lui ; une `fn` y ouvre son
corps, un `mod`, un `impl` ou le début du fichier signifient qu'il annonce la
fonction suivante.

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
DESACTIVE = re.compile(r"^\s*#\[cfg\(any\(\)\)\]")
ATTRIBUT = re.compile(r"^\s*#!?\[")
FONCTION = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:async\s+)?(?:const\s+)?"
    r"(?:unsafe\s+)?(?:extern\s+(?:\"[^\"]*\"|C)\s+)?fn\b"
)
# Élément qui ouvre une portée sans corps de fonction : le marqueur y annonce
# l'élément suivant au lieu de courir dans un corps.
ELEMENT = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?"
    r"(?:mod|impl|trait|struct|enum|union|type|use|macro_rules!)\b"
)

TITRES_REFUS = {
    "aucun": "marqueurs // spec: … sans `#[test]` (le marqueur n'annote pas un test : "
    "le poser sur la fonction de test)",
    "ignore": "marqueurs // spec: … sur un test `#[ignore]` (jamais lancé : retirer "
    "`#[ignore]` ou le marqueur)",
    "desactive": "marqueurs // spec: … sur un test désactivé par `#[cfg(any())]` "
    "(jamais compilé : retirer l'attribut ou le marqueur)",
}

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


def _marge(ligne: str) -> int:
    """Indentation d'une ligne, en caractères."""
    return len(ligne) - len(ligne.lstrip())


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


def _fonction_englobante(lignes: list[str], i: int) -> int | None:
    """Fonction dont le corps contient le marqueur en ligne `i`, sinon None.

    La portée se lit à l'indentation : on remonte les lignes au moins aussi
    indentées que le marqueur, puis on s'arrête à la première moins indentée
    qui ouvre une portée — `fn` (son corps) ou `mod`/`impl`/… (élément, donc le
    marqueur annonce la fonction suivante).
    """
    marge = _marge(lignes[i])
    for j in range(i - 1, -1, -1):
        ligne = lignes[j]
        if not ligne.strip() or _marge(ligne) >= marge:
            continue
        if FONCTION.match(ligne):
            return j
        if ELEMENT.match(ligne):
            return None
    return None


def _test_de(lignes: list[str], i: int) -> str:
    """`test`, `ignore`, `desactive` ou `aucun` pour le marqueur en ligne `i`."""
    englobante = _fonction_englobante(lignes, i)
    if englobante is not None:
        cible = englobante
    else:
        _, cible = _bloc(lignes, i + 1, +1)
        if cible is None or not FONCTION.match(lignes[cible]):
            return "aucun"

    attributs, _ = _bloc(lignes, cible - 1, -1)
    if any(DESACTIVE.match(a) for a in attributs):
        return "desactive"
    if any(IGNORE.match(a) for a in attributs):
        return "ignore"
    return "test" if any(TEST.match(a) for a in attributs) else "aucun"


def marqueurs() -> tuple[set[str], set[str], dict[str, list[str]]]:
    """(clés attachées à un `#[test]`, toutes les clés vues, marqueurs refusés
    par verdict, situés `crates/…/f.rs:12 → clé`).

    Toutes les clés vues servent à repérer un scénario renommé, même si son
    marqueur ne couvre rien.
    """
    couverts: set[str] = set()
    vues: set[str] = set()
    refus: dict[str, list[str]] = {"aucun": [], "ignore": [], "desactive": []}
    for chemin in sorted(CODE.rglob("*.rs")):
        lignes = chemin.read_text(encoding="utf-8", errors="ignore").splitlines()
        relatif = chemin.relative_to(CODE.parent).as_posix()
        for i, ligne in enumerate(lignes):
            trouve = MARQUEUR.match(ligne)
            if not trouve:
                continue
            cle = normaliser(trouve.group(1))
            vues.add(cle)
            verdict = _test_de(lignes, i)
            if verdict == "test":
                couverts.add(cle)
            else:
                refus[verdict].append(f"{relatif}:{i + 1} → {cle}")
    return couverts, vues, refus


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
    couverts, vues, refus = marqueurs()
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
    for verdict, situes in refus.items():
        if situes:
            afficher(TITRES_REFUS[verdict], situes)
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
