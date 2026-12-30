"""Shows which code of Typhon no test reaches.

Builds Typhon with counters into `target/coverage`, runs all tests, and lists what they leave out:
the place, and the code there. Names of crates or files shorten the list. `--show` shows the last
run again, and `--add` runs only the tests with a word in their name, on top of the last run. `--json`
prints nothing but the covered lines and all lines, of each crate and in total.

Several computers can share the tests: with `PART=1/3`, `--save FILE` keeps which lines that part
reaches, and `--join FILE FILE ...` adds the parts up. `--least 97.5` ends with 1 if fewer than 97.5 %
of the lines are covered.

Two things are only counted, and not in the list. An `unreachable!` is a claim like `assert!`: a test
that gets there fails. And a `?` that never had an error to pass on is no code that could be wrong.
What compiled programs do after `typhon build` isn't measured at all.

It needs `llvm-cov` and `llvm-profdata`: `rustup component add llvm-tools`, or LLVM from Homebrew.
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
from collections.abc import Iterator
from dataclasses import asdict, dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TARGET = ROOT / "target" / "coverage"
COUNTS = TARGET / "counts"
PROGRAMS = TARGET / "programs.json"
WIDTH = 100

# Many tests end a process by a signal or by `_exit`, and then nothing would write its counters. So
# they are in a file from the start: `%c` maps it into the memory of the process, and `%m` stands
# for one file that all processes of a program share.
COUNTERS = COUNTS / "%c%m.profraw"
if sys.platform == "darwin":
    # Only whole pages can be mapped, so these sections have to start with one.
    SECTIONS = ["cnts", "data", "bits"]
    FLAGS = [f"-Clink-arg=-Wl,-sectalign,__DATA,__llvm_prf_{name},0x4000" for name in SECTIONS]
else:
    FLAGS = ["-Cllvm-args=-runtime-counter-relocation"]
FLAGS.append("-Cinstrument-coverage")


@dataclass
class File:
    """What the tests reach in a file. A gap has the line and the column of its start and its end."""

    path: str
    claims: int = 0
    passed_on: int = 0
    gaps: list[tuple[int, int, int, int]] = field(default_factory=list)
    # Every line with code, and whether a test gets there.
    reached: list[tuple[int, bool]] = field(default_factory=list)

    @property
    def lines(self) -> int:
        return len(self.reached)

    @property
    def missed(self) -> int:
        return sum(not is_reached for _, is_reached in self.reached)


def cargo(*args: str) -> list[str]:
    # These come on top of the flags in `.cargo/config.toml`, which `RUSTFLAGS` would replace.
    flags = f'target."cfg(all())".rustflags={json.dumps(FLAGS)}'
    return ["cargo", "--config", flags, "test", "--workspace", "--target-dir", str(TARGET), *args]


def build() -> None:
    """Builds Typhon and its tests, and notes which programs that makes."""
    command = cargo("--no-run", "--message-format=json-render-diagnostics")
    done = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, check=True)
    made = [json.loads(line).get("executable") for line in done.stdout.splitlines()]
    PROGRAMS.write_text(json.dumps([path for path in made if path]))


def tool(name: str) -> str:
    """Finds one of LLVM's tools. The one that comes with Rust is sure to know Rust's files."""
    root = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    folders = [*map(str, Path(root).glob("lib/rustlib/*/bin")), "/opt/homebrew/opt/llvm/bin", os.environ["PATH"]]
    return shutil.which(name, path=os.pathsep.join(folders)) or sys.exit(f"`{name}` isn't there: see `--help`")


def measured() -> list[File]:
    merged = str(TARGET / "merged.profdata")
    subprocess.run([tool("llvm-profdata"), "merge", "--sparse", *COUNTS.glob("*.profraw"), "-o", merged], check=True)
    objects = [part for path in json.loads(PROGRAMS.read_text()) for part in ("--object", path)]
    command = [tool("llvm-cov"), "export", "--skip-functions", "--skip-expansions", "--instr-profile", merged]
    done = subprocess.run([*command, *objects], stdout=subprocess.PIPE, check=True)
    found = [(Path(file["filename"]), file["segments"]) for file in json.loads(done.stdout)["data"][0]["files"]]
    inside = [(path.relative_to(ROOT), segments) for path, segments in found if path.is_relative_to(ROOT / "crates")]
    return [read(path.as_posix(), segments) for path, segments in inside if path.parts[2] == "src"]


def read(path: str, segments: list[list[int]]) -> File:
    """Sums up a file. Each segment says how often the code from there to the next one runs."""
    file = File(path)
    # Unit tests are at the end of a file.
    code = (ROOT / path).read_text().split("#[cfg(test)]\nmod tests {")[0].splitlines()
    end = [len(code) + 1, 1]
    reached: dict[int, bool] = {}
    was_missed = False
    for (line, column, count, is_counted, _, is_between), after in zip(segments, segments[1:] + [end]):
        if line > len(code):
            break
        if not is_counted or is_between:
            continue
        text = code[line - 1][column - 1 :]
        file.claims += text.startswith("unreachable!")
        is_fine = count > 0 or text.startswith("unreachable!")
        for each in range(line, after[0] + (after[1] > 1)):
            reached[each] = reached.get(each, False) or is_fine
        if after[:2] == [line, column + 1] and text.startswith("?") and not is_fine:
            file.passed_on += 1
            continue
        if not is_fine:
            start = file.gaps.pop()[:2] if was_missed else (line, column)
            file.gaps.append((*start, *min(after[:2], end)))
        was_missed = not is_fine
    file.reached = list(reached.items())
    return file


def joined(parts: list[str]) -> list[File]:
    """Adds up what several runs have saved. Only whole lines are gaps then."""
    files: dict[str, File] = {}
    for file in [File(**file) for part in parts for file in json.loads(Path(part).read_text())]:
        same = files.setdefault(file.path, file)
        same.passed_on = min(same.passed_on, file.passed_on)
        both = zip(same.reached, file.reached, strict=True)
        same.reached = [(line, is_reached or also) for (line, is_reached), (_, also) in both]
    for file in files.values():
        file.gaps = [(line, 1, line + 1, 1) for line, is_reached in file.reached if not is_reached]
    return list(files.values())


def shown(file: File) -> Iterator[str]:
    code = (ROOT / file.path).read_text().splitlines()
    for line, column, last, end in file.gaps:
        place = f"{line}:{column}" + (f"-{last}" if last > line else "")
        yield f"  {place:<14} {code[line - 1][column - 1 : end - 1 if last == line else None].strip()[:WIDTH]}"


def total(name: str, files: list[File]) -> str:
    names = ["lines", "missed", "claims", "passed_on"]
    lines, missed, claims, passed_on = (sum(getattr(file, name) for file in files) for name in names)
    gaps = f"{sum(len(file.gaps) for file in files):5} gaps with {missed:5} of {lines:6} lines"
    return f"{name:<42} {share(files):6.2f} %  {gaps}  {claims:4} unreachable  {passed_on:4} ?"


def share(files: list[File]) -> float:
    return 100 - 100 * sum(file.missed for file in files) / max(sum(file.lines for file in files), 1)


def as_json(files: list[File]) -> dict[str, int]:
    lines = sum(file.lines for file in files)
    return {"covered": lines - sum(file.missed for file in files), "lines": lines}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("names", nargs="*", help="only list crates or files with these names")
    parser.add_argument("--show", action="store_true", help="show the last run again")
    parser.add_argument("--add", metavar="WORD", help="add the tests with this word in their name to the last run")
    parser.add_argument("--json", action="store_true", help="only print how many lines are covered, as JSON")
    parser.add_argument("--save", metavar="FILE", help="keep which lines are reached, for `--join`")
    parser.add_argument("--join", metavar="FILE", nargs="+", help="add up the runs that `--save` has kept")
    parser.add_argument("--least", metavar="SHARE", type=float, help="end with 1 if fewer lines are covered")
    args = parser.parse_args()
    if not args.show and not args.join:
        if args.add is None:
            shutil.rmtree(COUNTS, ignore_errors=True)
        build()
        where = {**os.environ, "LLVM_PROFILE_FILE": str(COUNTERS)}
        command = cargo("--no-fail-fast", *filter(None, [args.add]))
        subprocess.run(command, cwd=ROOT, env=where, stdout=sys.stderr if args.json else None, check=True)
    found = joined(args.join) if args.join else measured()
    if args.save:
        Path(args.save).write_text(json.dumps([asdict(file) for file in found]))
    files = [file for file in found if any(name in file.path for name in args.names or [""])]
    names = sorted({file.path.split("/")[1] for file in files})
    crates = {name: [file for file in files if file.path.startswith(f"crates/{name}/")] for name in names}
    if args.json:
        counts = {"total": as_json(files), "crates": {name: as_json(inside) for name, inside in crates.items()}}
        print(json.dumps(counts, indent=2))
    else:
        for file in files:
            if file.gaps:
                print(total(file.path, [file]), *shown(file), "", sep="\n")
        for name, inside in crates.items():
            print(total(name, inside))
        print(total("all", files))
    if args.least and share(files) < args.least:
        sys.exit(f"{share(files):.2f} % of the lines are covered, and {args.least} % were before: add tests")


if __name__ == "__main__":
    main()
