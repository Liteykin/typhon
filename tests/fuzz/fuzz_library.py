"""Gives modules of the library random input, on Typhon and on CPython.

python3 tests/fuzz/fuzz_library.py [seconds] [first seed] [names of programs...]

Each program in `tests/fuzz/library` makes its input from the seed that it gets as an argument, and
prints what the module does with it. Whatever differs is printed here, with the command for it.
"""

import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TYPHON = os.environ.get("TYPHON", str(ROOT / "target/debug/typhon"))


def result(*command: str) -> tuple[bytes, bytes, int]:
    done = subprocess.run(command, capture_output=True, timeout=300, stdin=subprocess.DEVNULL)
    return done.stdout, done.stderr, done.returncode


def difference(ours: bytes, theirs: bytes) -> str:
    pairs = zip(ours.splitlines() + [b""], theirs.splitlines() + [b""])
    place, (a, b) = next((at, pair) for at, pair in enumerate(pairs, 1) if pair[0] != pair[1])
    return f"line {place}\n  Typhon: {a[:300]!r}\n  Python: {b[:300]!r}"


def main() -> int:
    seconds = float(sys.argv[1]) if len(sys.argv) > 1 else 60.0
    first = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    programs = sorted((ROOT / "tests/fuzz/library").glob("*.py"))
    if names := sys.argv[3:]:
        programs = [path for path in programs if path.stem in names]
    failed = 0
    with tempfile.TemporaryDirectory() as folder:
        for path in programs:
            binary = f"{folder}/{path.stem}"
            built = result(TYPHON, "build", str(path), "-o", binary)
            if built[2] != 0:
                print(f"{path.stem} can't be built:\n{built[1].decode()}")
                failed += 1
                continue
            end, seed = time.monotonic() + seconds / len(programs), first
            while seed == first or time.monotonic() < end:
                ours, theirs = result(binary, str(seed)), result(sys.executable, str(path), str(seed))
                if ours[0] != theirs[0] or ours[2] != theirs[2]:
                    where = difference(ours[0] + ours[1], theirs[0] + theirs[1])
                    print(f"{path.stem} with seed {seed}: {where}")
                    failed += 1
                    break
                seed += 1
            print(f"{path.stem}: {seed - first} seeds")
    return min(failed, 1)


if __name__ == "__main__":
    sys.exit(main())
