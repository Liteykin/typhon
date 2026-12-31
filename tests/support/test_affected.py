"""Tests `affected.py`, with the crates that Typhon really has: `python3 tests/support/test_affected.py`."""

import tomllib
import unittest
from pathlib import Path

from affected import EVERYTHING, KINDS, MANIFESTS, affected

NAMES = {each["package"]["name"] for each in MANIFESTS.values()}


def changed(*paths: str) -> dict[str, str]:
    return affected([("M", path) for path in paths], MANIFESTS)


def crates(*paths: str) -> set[str]:
    found = changed(*paths)
    assert found["skip"] == "[]" and found["only"] == "", found
    return set(found["crates"].replace("-p ", "").split())


class Crates(unittest.TestCase):
    def test_the_last_one_stays_alone(self) -> None:
        self.assertEqual(crates("crates/typhon/src/main.rs"), {"typhon"})
        self.assertEqual(crates("crates/typhon/tests/run/main.rs"), {"typhon"})

    def test_a_late_one_affects_few(self) -> None:
        self.assertEqual(crates("crates/llvm/src/lib.rs"), {"typhon-llvm", "typhon"})
        self.assertEqual(crates("crates/native/src/code.rs"), {"typhon-native", "typhon-insight", "typhon"})

    def test_the_runtime_affects_both_generators(self) -> None:
        found = crates("crates/runtime/src/unicode/letters.bin")
        self.assertEqual(found, {"typhon-runtime", "typhon-native", "typhon-llvm", "typhon-insight", "typhon"})

    def test_the_first_one_affects_nearly_all(self) -> None:
        self.assertEqual(crates("crates/abi/Cargo.toml"), NAMES - {"typhon-base"})
        self.assertEqual(crates("crates/abi/src/lib.rs", "crates/base/src/set.rs"), NAMES)

    def test_every_kind_of_dependency_counts(self) -> None:
        for used in [
            "dev-dependencies.b.workspace = true", "build-dependencies = { b = { path = '../b' } }",
            "target.'cfg(unix)'.dependencies.b.workspace = true", "dependencies.c = { package = 'b', path = '../b' }",
        ]:  # fmt: skip
            with self.subTest(used):
                a, b = tomllib.loads(f"{used}\npackage.name = 'a'"), {"package": {"name": "b"}}
                self.assertEqual(affected([("M", "crates/b/src/lib.rs")], {"a": a, "b": b})["crates"], "-p a -p b")

    def test_all_crates_are_found_and_have_one_name(self) -> None:
        workspace = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]
        self.assertEqual(workspace["members"], ["crates/*"])
        self.assertLessEqual(set(workspace["dependencies"]), NAMES)

    def test_the_suite_runs_for_each_of_them(self) -> None:
        for folder in MANIFESTS:
            self.assertIn("typhon", crates(f"crates/{folder}/src/lib.rs", "tests/errors/lists/new.py", "README.md"))


class Programs(unittest.TestCase):
    def test_a_topic_stays_together(self) -> None:
        found = changed("tests/programs/imports/shop/parts/prices.py", "tests/failures/lists/pop.py", "docs/spec.md")
        only = "tests/failures/lists tests/programs/imports"
        self.assertEqual(found, {"skip": '["lint"]', "crates": "--workspace", "only": only})

    def test_a_small_kind_stays_together(self) -> None:
        self.assertEqual(changed("tests/typing/classes/a.txt", "tests/typing/async/b.py")["only"], "tests/typing")
        self.assertEqual(changed("tests/answers/costs.txt")["only"], "tests/answers")

    def test_a_program_without_a_topic_runs_all_of_them(self) -> None:
        self.assertEqual(changed("tests/programs/new.py", "tests/errors/a/b.py")["only"], "tests/errors tests/programs")

    def test_each_kind_is_there(self) -> None:
        self.assertLessEqual(KINDS, {folder.name for folder in Path("tests").iterdir()})


class Others(unittest.TestCase):
    def test_documentation_needs_nothing(self) -> None:
        self.assertEqual(changed("README.md", "docs/spec.md")["skip"], '["lint", "test"]')

    def test_the_website_needs_nothing(self) -> None:
        self.assertEqual(changed("website/index.html", "website/scripts/eye.js")["skip"], '["lint", "test"]')

    def test_the_unknown_needs_everything(self) -> None:
        for path in [
            "Cargo.toml", "Cargo.lock", "rustfmt.toml", "new.toml", ".cargo/config.toml", ".github/workflows/ci.yml",
            ".github/pull_request_template.md", "scripts/install.sh", "crates/new/src/lib.rs", "crates/README.md",
            "tests/tools/repair.py", "tests/speed/strict/fib.py", "tests/support/affected.py", "tests/new/a.py",
            "tests/programs", "LICENSE-MIT", "tests/programs/a b/c.py", 'docs/a\nskip=["test"]',
        ]:  # fmt: skip
            with self.subTest(path):
                self.assertEqual(changed(path), EVERYTHING)
                self.assertEqual(changed("docs/spec.md", path, "crates/llvm/src/lib.rs"), EVERYTHING)

    def test_what_is_gone_needs_everything(self) -> None:
        for path in ["README.md", "crates/llvm/src/late.rs", "tests/programs/lists/sorting.py"]:
            with self.subTest(path):
                self.assertEqual(affected([("D", path)], MANIFESTS), EVERYTHING)


if __name__ == "__main__":
    unittest.main()
