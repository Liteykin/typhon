"""Builds programs, measures them, and remembers every result.

A result belongs to everything that decides it: the program, its source and the compiler. While none
of these changes, nothing is measured again. So a run that was stopped goes on from there, and after
a change in Typhon only the numbers of Typhon are new.
"""

import ctypes
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable
from dataclasses import asdict, dataclass, field
from datetime import datetime
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CASES = ROOT / "tests" / "speed"
OUT = Path(os.environ.get("SPEED_DIR", ROOT / "target" / "speed"))
HISTORY = CASES / "history.jsonl"
TYPHON = os.environ.get("TYPHON", str(ROOT / "target" / "release" / "typhon"))
RUST = ["rustc", "--edition=2024", "-Copt-level=3", "-Ccodegen-units=1", "-Cpanic=abort"]
# Further options for the smallest and fastest Rust program.
SMALLEST = ["-Clto=fat", "-Cstrip=symbols"]
IS_MAC = sys.platform == "darwin"

type Numbers = dict[str, float]


@dataclass(frozen=True)
class Case:
    """A program that exists in Python and in Rust."""

    name: str
    folder: str

    @property
    def python(self) -> Path:
        return CASES / self.folder / f"{self.name}.py"

    @property
    def rust(self) -> Path:
        return self.python.with_suffix(".rs")

    @property
    def proven(self) -> Path:
        """The program for strict mode."""
        strict = CASES / "strict" / f"{self.name}.py"
        return strict if strict.exists() else self.python

    @property
    def about(self) -> str:
        return self.python.read_text().split('"""')[1].splitlines()[0]


@dataclass(frozen=True)
class Result:
    """The numbers of one program in one of its forms. `source` and `tools` say what decided them,
    and `answer` what it printed."""

    program: str
    kind: str
    source: str
    tools: str
    answer: str
    commit: str
    numbers: Numbers
    at: str = field(default_factory=lambda: datetime.now().isoformat(" ", "minutes"))


class History:
    """All results so far, one per line, with the newest at the end."""

    def __init__(self, path: Path) -> None:
        self.path = path
        lines = path.read_text().splitlines() if path.exists() else []
        self.results = [Result(**json.loads(line)) for line in lines]

    def add(self, result: Result) -> None:
        self.results.append(result)
        with self.path.open("a") as file:
            print(json.dumps(asdict(result)), file=file)

    def find(self, program: str, kind: str, source: str, tools: str) -> Result | None:
        wanted = program, kind, source, tools
        found = (r for r in reversed(self.results) if (r.program, r.kind, r.source, r.tools) == wanted)
        return next(found, None)

    def before(self, result: Result) -> Result | None:
        """The last one from other tools for the same source."""
        wanted = result.program, result.kind, result.source
        others = (r for r in reversed(self.results) if (r.program, r.kind, r.source) == wanted)
        return next((r for r in others if r.tools != result.tools), None)


def output(command: list[str]) -> str:
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"{' '.join(command)}\n{done.stdout}{done.stderr}")
    return done.stdout


# The offsets of these numbers in a `rusage_info_v4` of macOS, in units of 8 bytes.
COUNTERS = {"memory": 30, "ran": 31, "cycles": 32}


def counters(process: int) -> Numbers:
    """The counters of macOS for a process that has ended, but wasn't waited for yet."""
    words = (ctypes.c_uint64 * 37)()
    if ctypes.CDLL(None).proc_pid_rusage(process, 4, words):
        sys.exit("macOS doesn't tell how much a program did")
    return {name: float(words[place]) for name, place in COUNTERS.items()}


def measure(
    command: list[str], most: int = 7, *, is_cold: bool = False, allowed: tuple[int, ...] = (0,)
) -> tuple[str, Numbers]:
    """Runs a program up to `most` times, fewer if that takes long. Returns its output, and the
    lowest value of each number. `work` is processor time, also that of programs it starts."""
    best: Numbers = {}
    text, start = "", time.perf_counter()
    cache = tempfile.TemporaryDirectory()
    for round in range(most):
        if round >= 2 and time.perf_counter() - start > 2:
            break
        # Only the key stays, which Typhon makes once for each user.
        for result in Path(cache.name).glob("typhon/*.typhon"):
            result.unlink()
        with tempfile.TemporaryFile("w+") as out:
            environment = os.environ | ({"TYPHON_CACHE_DIR": cache.name} if is_cold else {})
            begin = time.perf_counter()
            process = subprocess.Popen(
                command, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.PIPE if len(allowed) > 1 else None,
                env=environment,
            )
            if process.stderr:
                process.stderr.read()
            os.waitid(os.P_PID, process.pid, os.WEXITED | os.WNOWAIT)
            found = {"time": time.perf_counter() - begin}
            if IS_MAC:
                found |= counters(process.pid)
            _, status, usage = os.wait4(process.pid, 0)
            found |= {"work": usage.ru_utime + usage.ru_stime}
            found.setdefault("memory", usage.ru_maxrss * 1024)
            process.returncode = os.waitstatus_to_exitcode(status)
            if process.returncode not in allowed:
                sys.exit(f"{' '.join(command)} ended with {process.returncode}")
            out.seek(0)
            text = out.read()
        best = {name: min(best.get(name, value), value) for name, value in found.items()}
    cache.cleanup()
    return text, best


def digest(*parts: str | bytes) -> str:
    whole = hashlib.sha256()
    for part in parts:
        whole.update(part.encode() if isinstance(part, str) else part)
    return whole.hexdigest()[:12]


@cache
def version(tool: str) -> str:
    return output([tool, "--version"])


@cache
def typhon() -> str:
    return digest(Path(TYPHON).read_bytes())


@cache
def commit() -> str:
    done = subprocess.run(["git", "-C", ROOT, "rev-parse", "--short", "HEAD"], capture_output=True, text=True)
    return done.stdout.strip() if not done.returncode else ""


def generated(assembly: str) -> int:
    """Counts the machine instructions in assembly text."""
    return len(re.findall(r"^\t[a-z][\w.]*(?:\s|$)", assembly, re.MULTILINE))


def rust(case: Case, *options: str) -> tuple[str, Numbers]:
    """Builds the Rust program and runs it. `quick` is the time that it takes with usual options."""
    built = str(OUT / f"{case.name}{digest(*options)}")
    command = [*RUST, *options, str(case.rust)]
    _, usual = measure(["rustc", "-O", "--edition=2024", str(case.rust), "-o", built], 2)
    _, building = measure([*command, *SMALLEST, "-o", built], 2)
    building["quick"] = usual["time"]
    output([*command, "--emit=asm", "-o", f"{built}.s"])
    return finished(built, building, Path(f"{built}.s").read_text())


def compiled(source: Path, *options: str) -> tuple[str, Numbers]:
    """Builds the Python program with Typhon and runs it."""
    built = str(OUT / f"{source.stem}{digest(*options, 'typhon')}")
    command = [TYPHON, "build", *options, str(source)]
    _, building = measure([*command, "-o", built], 3)
    return finished(built, building, output([*command, "--emit", "asm"]))


def finished(built: str, building: Numbers, assembly: str) -> tuple[str, Numbers]:
    text, numbers = measure([built])
    size = Path(built).stat().st_size
    more = {"size": size, "generated": generated(assembly), "building": building["work"], "wait": building["time"]}
    return text, numbers | more | {name: building[name] for name in ("quick",) if name in building}


@dataclass(frozen=True)
class Kind:
    """A way to run a program. `tools` names all that decides the numbers besides its source."""

    title: str
    tools: Callable[[], str]
    run: Callable[[Case], tuple[str, Numbers]]
    source: Callable[[Case], Path] = lambda case: case.python


def rustc() -> str:
    return digest(version("rustc"), *RUST, *SMALLEST)


def with_clang() -> str:
    return digest(typhon(), version("clang"))


KINDS = {
    "rust": Kind("Rust", rustc, lambda case: rust(case, "-Coverflow-checks=off"), lambda case: case.rust),
    "checked": Kind(
        "Rust that checks for overflow", rustc, lambda case: rust(case, "-Coverflow-checks=on"), lambda case: case.rust
    ),
    "build": Kind("`typhon build`", with_clang, lambda case: compiled(case.python)),
    "strict": Kind(
        "`typhon build --strict`", with_clang, lambda case: compiled(case.proven, "--strict"), lambda case: case.proven
    ),
    "run": Kind(
        "`typhon run`, with compiling", typhon, lambda case: measure([TYPHON, "run", str(case.python)], 3, is_cold=True)
    ),
    "python": Kind(
        "CPython", lambda: digest(sys.version), lambda case: measure([sys.executable, str(case.python)], 3)
    ),
    "check": Kind("`typhon check`", typhon, lambda case: ("", measure([TYPHON, "check", str(case.python)])[1])),
}


def result_of(case: Case, kind: str, history: History, *, again: bool) -> Result:
    """The numbers of a program, from the history if nothing has changed since."""
    how = KINDS[kind]
    program, source, tools = f"{case.folder}/{case.name}", digest(how.source(case).read_bytes()), how.tools()
    known = history.find(program, kind, source, tools)
    if known and not again:
        return known
    text, numbers = how.run(case)
    result = Result(program, kind, source, tools, digest(text), commit(), numbers)
    history.add(result)
    return result


def project(path: Path, history: History, *, again: bool) -> Result:
    """What the compiler itself needs to check a file, or all files in a folder."""
    files = sorted(path.rglob("*.py")) if path.is_dir() else [path]
    texts = [file.read_bytes() for file in files]
    source = digest(*texts)
    known = history.find(str(path), "project", source, typhon())
    if known and not again:
        return known
    # Finding mistakes is a part of the work, so they are fine here.
    _, numbers = measure([TYPHON, "check", str(path)], allowed=(0, 2))
    numbers |= {"files": len(files), "lines": sum(text.count(b"\n") for text in texts)}
    result = Result(str(path), "project", source, typhon(), "", commit(), numbers)
    history.add(result)
    return result


def computer() -> str:
    if IS_MAC:
        chip, memory = (output(["sysctl", "-n", name]).strip() for name in ("machdep.cpu.brand_string", "hw.memsize"))
        return f"{chip}, {int(memory) >> 30} GB, macOS {platform.mac_ver()[0]}"
    chip = re.search(r"model name\s*: (.*)", Path("/proc/cpuinfo").read_text())
    memory = os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES")
    return f"{chip[1] if chip else platform.machine()}, {memory >> 30} GB, Linux {platform.release()}"
