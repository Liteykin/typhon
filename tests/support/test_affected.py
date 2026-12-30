"""Tests `affected.py`, with the crates that Typhon really has: `python3 tests/support/test_affected.py`."""

import json
import unittest

from affected import EVERYTHING, KINDS, affected, output

PACKAGES = json.loads(output("cargo", "metadata", "--no-deps", "--format-version", "1"))["packages"]


def changed(*paths: str) -> dict[str, str]:
    return affected([("M", path) for path in paths], PACKAGES)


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
        every = {package["name"] for package in PACKAGES}
        self.assertEqual(crates("crates/abi/Cargo.toml"), every - {"typhon-base", "typhon-syntax"})
        self.assertEqual(crates("crates/abi/src/lib.rs", "crates/base/src/set.rs"), every)

    def test_the_suite_runs_for_each_of_them(self) -> None:
        for package in PACKAGES:
            folder = package["manifest_path"].split("/")[-2]
            self.assertIn("typhon", crates(f"crates/{folder}/src/lib.rs", "tests/errors/lists/new.py", "README.md"))


class Programs(unittest.TestCase):
    def test_a_topic_stays_together(self) -> None:
        found = changed("tests/programs/imports/shop/parts/prices.py", "tests/failures/lists/pop.py", "docs/spec.md")
        only = "tests/failures/lists tests/programs/imports"
        self.assertEqual(found, {"skip": '["lint"]', "crates": "--workspace", "only": only})

    def test_a_small_kind_stays_together(self) -> None:
        self.assertEqual(changed("tests/typing/classes/a.txt", "tests/typing/async/b.py")["only"], "tests/typing")
        self.assertEqual(changed("tests/answers/costs.txt")["only"], "tests/answers")

    def test_each_kind_is_there(self) -> None:
        found = output("git", "ls-files", "tests").splitlines()
        self.assertLessEqual(KINDS, {path.split("/")[1] for path in found})


class Others(unittest.TestCase):
    def test_documentation_needs_nothing(self) -> None:
        self.assertEqual(changed("README.md", "docs/spec.md")["skip"], '["lint", "test"]')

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
                self.assertEqual(affected([("D", path)], PACKAGES), EVERYTHING)


if __name__ == "__main__":
    unittest.main()
