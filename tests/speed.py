"""Compares the speed of Typhon with that of Rust and CPython, and with that of its last version.

Each program in `tests/speed` exists in Python and in Rust. Those in `large` are realistic, and
each one in `small` tests a single feature. Without a name, all of them are measured.

It shows cycles, instructions, memory, the size of the program, the amount of generated code, and
the processor time for compiling. Below that is where Typhon is farthest from Rust, and what
changed since another version of Typhon was measured. Every result is kept in
`tests/speed/history.jsonl`, and only what can have changed is measured again.

`--checked` compares with Rust programs that check for overflow, as Typhon has to.
`--run` measures `typhon run` instead of `typhon build`.
`--strict` builds in strict mode. If a program needs an `assert` for that, this version of it is
in `tests/speed/strict`. The one in Rust stays the same.

`--projects PATH...` measures the compiler itself instead: what `typhon check` needs for each of
these files or folders.
`--write PAGE.md` writes a page about everything, for which the computer should have nothing else
to do.
`--live FOLDER` also works where others use the computer, as after each change of `main` on GitHub. It
adds the commit to the history in this folder, and writes `speed.md` there, which says what has changed.
"""

import argparse
import sys
from pathlib import Path

from bench import live
from bench.measure import CASES, HISTORY, KINDS, OUT, ROOT, Case, History, project, result_of
from bench.page import FOLDERS, SHOWN, write
from bench.report import compare, projects


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("names", nargs="*", metavar="name")
    parser.add_argument("--checked", action="store_true")
    ours = parser.add_mutually_exclusive_group()
    ours.add_argument("--run", action="store_const", dest="ours", const="run", default="build")
    ours.add_argument("--strict", action="store_const", dest="ours", const="strict")
    parser.add_argument("--projects", nargs="*", type=Path, metavar="PATH")
    parser.add_argument("--write", type=Path, metavar="PAGE.md")
    parser.add_argument("--live", type=Path, metavar="FOLDER")
    parser.add_argument("--again", action="store_true", help="measure also what is known")
    parser.add_argument("--top", type=int, default=20, help="how many of the largest gaps to list")
    parser.add_argument("--fail", action="store_true", help="end with 1 if something got worse")
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    history = History(HISTORY)

    if args.projects is not None:
        paths = args.projects or [ROOT / "tests" / "programs", CASES]
        paths = [path.relative_to(ROOT) if path.is_relative_to(ROOT) else path for path in paths]
        is_worse = projects([project(path, history, again=args.again) for path in paths], history)
        sys.exit(args.fail and is_worse)

    every = [Case(file.stem, folder) for folder in FOLDERS for file in sorted((CASES / folder).glob("*.py"))]
    if unknown := set(args.names) - {case.name for case in every}:
        sys.exit(f"there is no {', '.join(sorted(unknown))} in {CASES}")
    cases = [case for case in every if not args.names or case.name in args.names]
    if args.live:
        print(live.write(args.live, live.entry_of(cases), cases))
        return
    kinds = [*SHOWN, "check"] if args.write else ["checked" if args.checked else "rust", args.ours]
    found = {}
    for number, case in enumerate(cases, 1):
        print(f"\r{number} of {len(cases)}: {case.name:20}", end="", file=sys.stderr, flush=True)
        # Only the small programs can all be proven.
        own = [kind for kind in kinds if kind != "strict" or case.folder == "small" or not args.write]
        found[case] = {kind: result_of(case, kind, history, again=args.again) for kind in own}
    print(file=sys.stderr)

    if args.write:
        for case, results in found.items():
            for kind in results.keys() - {"check"}:
                if results[kind].answer != results["rust"].answer:
                    sys.exit(f"{case.name}: {KINDS[kind].title} prints something else than Rust")
        write({case: {kind: result.numbers for kind, result in results.items()} for case, results in found.items()},
              args.write)
        return
    theirs, ours = kinds
    pairs = [(results[ours], results[theirs]) for results in found.values()]
    sys.exit(compare(pairs, history, args.top) and args.fail)


if __name__ == "__main__":
    main()
