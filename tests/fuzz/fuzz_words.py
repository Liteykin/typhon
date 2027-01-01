"""Writes programs that mention random parts of Python's library, and lets Typhon check them.

    python3 tests/fuzz/fuzz_words.py <programs> [first seed]

Which parts of the library a program gets depends on the words in it, on formats of `struct`, and on what its own files
are called. Hardly any of these programs makes sense, so CPython has no part in this: Typhon can take them or refuse
them with a message, but never end in another way.
"""

import os
import random
import re
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from limited import run

ROOT = Path(__file__).resolve().parents[2]
TYPHON = os.environ.get("TYPHON", str(ROOT / "target/release/typhon"))
LIBRARY = ROOT / "crates/base/src/library"

# Modules that only mean something to the parser.
MODULES = ["abc", "enum", "operator", "os.path", "typing", "xml.parsers.expat"]

# What the parser or the checker looks for in a program.
SPECIAL = """
vars(x)|getattr(x, "a")|setattr(x, "a", 1)|x.__dict__|x.args|x.args = 1|memoryview(b"")|b"x"|x.decode()|sum([1j])|complex(1)
open("a")|open("a", "rb")|print(1, file=x)|sys.stdout = x|with redirect_stdout(x): pass|x.__traceback__|x.add_note("")
Ellipsis|compile("1", "", "eval")|class A(Enum): pass|class A(Flag): pass|class A(dict): pass|SimpleNamespace(a=1)
UnicodeDecodeError("a")|def __iter__(self): pass|def __getitem__(self, at): pass|def __del__(self): pass|__set_name__
min(x, key=f)|t"{x}"|yield|TypeIs|[x for x in y]|del x|unittest.main()
"""


class Words:
    def __init__(self) -> None:
        files = [(path, path.read_text()) for path in sorted(LIBRARY.rglob("*.py"))]
        self.names = sorted({name for _, text in files for name in re.findall(r"(?:\bdef|\bclass|^) *(\w+)(?=[(\[:]| = )", text, re.M)})
        paths = [path.relative_to(LIBRARY).with_suffix("").as_posix().replace("/", ".") for path, _ in files]
        self.modules = sorted({*paths, *MODULES} - {"builtins"})
        self.special = SPECIAL.replace("\n", "|").strip("|").split("|")

    def text(self, r: random.Random) -> str:
        name, lines = lambda: r.choice(self.names), []
        for module in r.sample(self.modules, r.choice([0, 1, 1, 2, 3, 6])):
            ways = [f"import {module}", f"import {module} as m{len(lines)}", f"from {module} import {name()}, {name()}"]
            lines.append(r.choice([*ways, f"from {module} import *"]))
        for _ in range(r.choice([0, 0, 0, 1, 2, 3])):
            form = r.choice(["<", ">", "!", ""]) + "".join(r.choices("bBhHiIqQfd?s", k=r.randint(1, 4)))
            call = r.choice(["pack({}, 1)", "unpack({}, x)", "iter_unpack({}, x)", "pack_into({}, x, 0, 1)", "Struct({}).unpack_from(x)"])
            lines += ["import struct", f"struct.{call.format(repr(form))}"]
        for _ in range(r.randint(0, 8)):
            lines.append(r.choice([r.choice(self.special), f"x.{name()}()", f"{name()}({name()})"]))
        return "\n".join(lines) + "\n"

    def write(self, folder: Path, seed: int) -> None:
        """A program, often with files that are called like modules of Python."""
        r = random.Random(seed)
        main = self.text(r)
        for module in r.sample(self.modules, r.choice([0, 0, 0, 1, 2])):
            path = folder / (module.replace(".", "/") + ".py")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(self.text(r))
            main += f"import {module}\n"
        (folder / "main.py").write_text(main)


def ends_well(words: Words, seed: int) -> bool:
    with tempfile.TemporaryDirectory() as folder:
        words.write(Path(folder), seed)
        how = [[], ["--strict"], ["--diff"]][seed % 3]
        done = run([TYPHON, "check", *how, "main.py"], 60, cwd=folder, env=os.environ | {"TYPHON_CACHE_DIR": os.devnull})
        if done.returncode in (0, 2):
            return True
        files = "".join(f"# {path.relative_to(folder)}\n{path.read_text()}\n" for path in sorted(Path(folder).rglob("*.py")))
        print(f"seed {seed} with {how} ends with {done.returncode}:\n{done.stderr[-1000:]}\n{files}")
        return False


def main() -> None:
    count, first = int(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 0
    words = Words()
    with ThreadPoolExecutor(3) as pool:
        bad = sum(not good for good in pool.map(lambda seed: ends_well(words, seed), range(first, first + count)))
    print(f"{count} programs, {bad} without an answer")
    sys.exit(bad > 0)


if __name__ == "__main__":
    main()
