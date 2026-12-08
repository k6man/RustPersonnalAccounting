#!/usr/bin/env python3
"""Tests de `scripts/verifier_specs.py` — stdlib seule (unittest).

Le script calcule ses chemins depuis sa position ; ces tests lui substituent un
dépôt factice (specs, crates, fichier de dette) dans un dossier temporaire et
appellent `main()` en capturant stdout/stderr.
"""

from __future__ import annotations

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import verifier_specs as vs

SPEC = """# cap Specification

## Purpose
Rien.

## Requirements

### Requirement: Un besoin
Le système SHALL faire quelque chose.

#### Scenario: Un cas
- **WHEN** on agit
- **THEN** il se passe ceci
"""

CLE = "cap/Un besoin/Un cas"


class VerifierSpecsTest(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        racine = Path(self._tmp.name)
        (racine / "openspec" / "specs" / "cap").mkdir(parents=True)
        (racine / "openspec" / "specs" / "cap" / "spec.md").write_text(
            SPEC, encoding="utf-8"
        )
        (racine / "openspec" / "changes").mkdir()
        (racine / "crates").mkdir()
        self.racine = racine
        self.test_rs = racine / "crates" / "test.rs"
        self.dette = racine / "openspec" / "specs-tests-non-couverts.txt"
        self._anciens = (vs.SPECS, vs.CHANGES, vs.CODE, vs.DETTE)
        vs.SPECS = racine / "openspec" / "specs"
        vs.CHANGES = racine / "openspec" / "changes"
        vs.CODE = racine / "crates"
        vs.DETTE = self.dette

    def tearDown(self) -> None:
        vs.SPECS, vs.CHANGES, vs.CODE, vs.DETTE = self._anciens
        self._tmp.cleanup()

    # ------------------------------------------------------------ helpers ---

    def marquer(self) -> None:
        self.test_rs.write_text(f"// spec: {CLE}\n#[test]\nfn t() {{}}\n", encoding="utf-8")

    def ecrire_dette(self, *entrees: str) -> None:
        entete = "# dette de traçabilité, soldée : aucune entrée acceptée\n"
        self.dette.write_text(entete + "".join(f"{e}\n" for e in entrees), encoding="utf-8")

    def executer(self, *args: str) -> tuple[int, str, str]:
        sortie, erreur = io.StringIO(), io.StringIO()
        ancien = sys.argv
        sys.argv = ["verifier_specs.py", *args]
        try:
            with contextlib.redirect_stdout(sortie), contextlib.redirect_stderr(erreur):
                code = vs.main()
        finally:
            sys.argv = ancien
        return code, sortie.getvalue(), erreur.getvalue()

    # --------------------------------------------------------------- cas ---

    def test_vert_quand_tout_est_marque(self) -> None:
        self.marquer()
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 0, sortie)
        self.assertIn("sans marqueur : 0", sortie)

    def test_fichier_de_dette_absent_ne_bloque_pas(self) -> None:
        self.marquer()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 0, sortie)

    def test_scenario_sans_marqueur_refuse(self) -> None:
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("scénarios sans test", sortie)
        self.assertIn(CLE, sortie)

    def test_entree_de_dette_refusee_meme_si_couverte(self) -> None:
        self.marquer()
        self.ecrire_dette(CLE)
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("entrées interdites", sortie)
        self.assertIn(CLE, sortie)

    def test_entree_et_marqueur_manquant_donnent_les_deux_messages(self) -> None:
        # C'est le trou d'avant le gel : l'entrée taisait le scénario sans test.
        self.ecrire_dette(CLE)
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("scénarios sans test", sortie)
        self.assertIn("entrées interdites", sortie)

    def test_marqueur_dans_le_corps_du_test_accepte(self) -> None:
        # Forme réelle du dépôt : le marqueur court dans le corps du test.
        self.test_rs.write_text(
            f"#[test]\nfn t() {{\n    let x = 1;\n    // spec: {CLE}\n    assert_eq!(x, 1);\n}}\n",
            encoding="utf-8",
        )
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 0, sortie)

    def test_marqueur_au_dessus_de_l_attribut_accepte(self) -> None:
        self.test_rs.write_text(f"// spec: {CLE}\n#[test]\nfn t() {{}}\n", encoding="utf-8")
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 0, sortie)

    def test_marqueur_devant_une_fonction_ordinaire_refuse(self) -> None:
        self.test_rs.write_text(f"// spec: {CLE}\nfn pas_un_test() {{}}\n", encoding="utf-8")
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("sans `#[test]`", sortie)
        self.assertIn("crates/test.rs:1", sortie)
        # Le scénario n'est plus couvert : il redevient visible, deux messages.
        self.assertIn("scénarios sans test", sortie)

    def test_marqueur_sur_un_test_ignore_refuse(self) -> None:
        self.test_rs.write_text(
            f"#[test]\n// spec: {CLE}\n#[ignore]\nfn t() {{}}\n", encoding="utf-8"
        )
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("`#[ignore]`", sortie)
        self.assertIn("crates/test.rs:2", sortie)

    def test_marqueur_devant_un_module_refuse(self) -> None:
        # Un `mod tests {` n'est pas un test : le marqueur n'annote rien.
        self.test_rs.write_text(
            f"// spec: {CLE}\nmod tests {{\n    #[test]\n    fn t() {{}}\n}}\n",
            encoding="utf-8",
        )
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("sans `#[test]`", sortie)

    def test_marqueur_dans_une_signature_multiligne_accepte(self) -> None:
        self.test_rs.write_text(
            f"#[test]\nfn t(\n) {{\n    // spec: {CLE}\n    assert!(true);\n}}\n",
            encoding="utf-8",
        )
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 0, sortie)

    def test_marqueur_au_niveau_d_un_module_apres_une_fonction(self) -> None:
        # Cas réel (viewmodel.rs) : le marqueur est plus indenté que la fonction
        # du module au-dessus, mais il est au niveau du `mod`, pas dans un corps.
        self.test_rs.write_text(
            "fn autre() {}\n\nmod tests {\n    use super::*;\n\n"
            f"    // spec: {CLE}\n    #[test]\n    fn t() {{}}\n}}\n",
            encoding="utf-8",
        )
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 0, sortie)

    def test_marqueur_apres_un_test_ferme_refuse(self) -> None:
        # Le marqueur ne doit pas emprunter le `#[test]` du test précédent.
        self.test_rs.write_text(
            f"#[test]\nfn t() {{}}\n\n// spec: {CLE}\nfn helper() {{}}\n", encoding="utf-8"
        )
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("sans `#[test]`", sortie)
        self.assertIn("crates/test.rs:4", sortie)

    def test_marqueur_sur_un_test_desactive_refuse(self) -> None:
        # `#[cfg(any())]` : le test n'est jamais compilé, donc jamais lancé.
        self.test_rs.write_text(
            f"#[cfg(any())]\n#[test]\n// spec: {CLE}\nfn t() {{}}\n", encoding="utf-8"
        )
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("`#[cfg(any())]`", sortie)
        self.assertIn("crates/test.rs:3", sortie)

    def test_marqueur_sans_scenario_refuse(self) -> None:
        self.test_rs.write_text("// spec: cap/Un besoin/Un autre cas\n", encoding="utf-8")
        self.ecrire_dette()
        code, sortie, _ = self.executer()
        self.assertEqual(code, 1, sortie)
        self.assertIn("sans scénario correspondant", sortie)

    def test_argument_inconnu_refuse(self) -> None:
        self.marquer()
        self.ecrire_dette()
        code, _, erreur = self.executer("--ecrire-dette")
        self.assertEqual(code, 2)
        self.assertIn("argument inconnu", erreur)


if __name__ == "__main__":
    unittest.main()
