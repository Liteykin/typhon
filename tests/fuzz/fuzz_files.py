"""Compares files on Typhon and on CPython with random operations.

    python3 tests/fuzz/fuzz_files.py <seconds> [first seed] [--build]
"""

import os
import random
import re
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TYPHON = os.environ.get("TYPHON", os.path.join(ROOT, "target/release/typhon"))
PROGRAM = os.path.join(ROOT, "tests/files/operations.py")
MODES = ["r", "w", "a", "x", "r+", "w+", "a+", "x+", "rw", "z"]
NEWLINES = ["-", "-", "-", "\\e", "\\n", "\\r", "\\r\\n", "q"]
TEXTS = ["a", "one\\n", "\\r", "\\r\\n", "é", "€uro\\n", "😀", "x\\ry", "\\n", "word\\sand\\sword\\r\\n", "\\n\\r"]
SIZES = [-1, 0, 1, 2, 3, 7, 50, 1000, 8191, 8192, 8193, 70000]
COUNTS = [1, 1, 1, 2, 5, 100, 1500, 9000]


def operation(r: random.Random) -> str:
    path = r.choice(["one", "one", "two"])
    match r.randrange(20):
        case 0 | 1 | 2:
            return f"open {path} {r.choice(MODES[:8] if r.random() < 0.95 else MODES)} {r.choice(NEWLINES)}"
        case 3 | 4 | 5:
            return f"read {r.choice(SIZES)} {path}"
        case 6 | 7 | 8:
            return f"line {r.choice(SIZES)} {path}"
        case 9:
            return f"next {path}"
        case 10:
            return f"lines {path}"
        case 11 | 12 | 13 | 14:
            return f"write {r.choice(TEXTS)} {r.choice(COUNTS)} {path}"
        case 15 | 16:
            return f"seek {r.choice([0, 0, 0, 0, 1, 2, -1])} {r.choice([0, 0, 0, 1, 2, 2, 3])} {path}"
        case 17:
            return f"tell {path}"
        case 18:
            return f"flush {path}"
        case _:
            return f"close {path}" if r.random() < 0.8 else "clear"


def plain(out: str) -> str:
    """CPython adds the state of its decoder to some positions, so their values aren't compared."""
    return "\n".join(
        "(a place)" if re.search(r" (tell|seek 0 1) .* \d{18,}$", line) else line for line in out.splitlines()
    )


def outcome(command: list[str], script: str) -> tuple[str, str, int, dict[str, bytes]]:
    with tempfile.TemporaryDirectory() as folder:
        result = subprocess.run(command, input=script.encode(), capture_output=True, cwd=folder, timeout=60)
        files = {name: open(os.path.join(folder, name), "rb").read() for name in sorted(os.listdir(folder))}
    return plain(result.stdout.decode()), result.stderr.decode(), result.returncode, files


def main() -> None:
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    end, seed = time.time() + float(args[0]), int(args[1]) if len(args) > 1 else 0
    first, wrong = seed, 0
    with tempfile.TemporaryDirectory() as folder:
        ours = [TYPHON, "run", PROGRAM]
        if "--build" in sys.argv:
            ours = [os.path.join(folder, "program")]
            subprocess.run([TYPHON, "build", PROGRAM, "-o", ours[0]], check=True)
        while time.time() < end:
            r = random.Random(seed)
            script = "".join(operation(r) + "\n" for _ in range(r.choice([10, 30, 100])))
            (out, err, code, files), theirs = outcome(ours, script), outcome([sys.executable, PROGRAM], script)
            if "(a place)" in theirs[0]:
                known = theirs[0].splitlines()
                out = "\n".join(
                    "(a place)" if "(a place)" in known[i : i + 1] else line for i, line in enumerate(out.splitlines())
                )
            if (out, code, files) != (theirs[0], theirs[2], theirs[3]):
                # Typhon may stop where it can't do the same, but only with a message.
                if code != 3 or not theirs[0].startswith(out):
                    wrong += 1
                    lines = zip(out.splitlines() + ["(end)"], theirs[0].splitlines() + ["(end)"])
                    number, pair = next(
                        ((i, pair) for i, pair in enumerate(lines) if pair[0] != pair[1]), (0, ("files", ""))
                    )
                    print(
                        f"seed {seed}: different at line {number}\n  Typhon:  {pair[0]}\n  Python: {pair[1]}\n{err[-300:]}"
                    )
            seed += 1
    print(f"{seed - first} programs, {wrong} different")
    sys.exit(wrong > 0)


main()
