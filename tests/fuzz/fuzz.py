"""Writes random typed programs and checks that Typhon and CPython agree on them.

    python3 tests/fuzz/fuzz.py [seconds] [first seed] [--build] [kind ...]

With `--build`, every program also goes through `typhon build`, which takes longer. The kinds are
`--numbers`, `--objects`, `--functions`, `--shapes`, `--names`, `--unions`, `--library` and
`--values`. Without any of them, all kinds are written. `JOBS` in the environment limits how many
programs run at the same time, and `SHOWN` limits how many differences are printed.

CPython runs a copy of each program that also stops at the exact operation where Typhon has to,
because a power isn't a real number or isn't an int. So output, exceptions, tracebacks and stops
are all compared.
"""

import ast
import io
import os
import random
import re
import signal
import sys
import tempfile
import time
import traceback
from collections import Counter
from contextlib import redirect_stdout
from multiprocessing import Pool
from pathlib import Path

from claims import judge
from limited import MEMORY, memory_of, run
from writers import FunctionWriter, ObjectWriter, Writer
from writers_library import LibraryWriter
from writers_values import ValueWriter
from writers_names import NameWriter
from writers_shapes import ShapeWriter
from writers_unions import UnionWriter

ROOT = Path(__file__).resolve().parent.parent.parent
TYPHON = os.environ.get("TYPHON", ROOT / "target/release/typhon")
# Python continues where Typhon stops with these messages. The output has to agree up to there.
LIMITS = "with NaN|whether NaN is found|\\(like NaN\\)|it is `None` again|can't catch it"
BUILD = "--build" in sys.argv
WRITERS = {
    "--numbers": Writer,
    "--objects": ObjectWriter,
    "--functions": FunctionWriter,
    "--shapes": ShapeWriter,
    "--names": NameWriter,
    "--unions": UnionWriter,
    "--library": LibraryWriter,
    "--values": ValueWriter,
}
CHOSEN = [kind for name, kind in WRITERS.items() if name in sys.argv] or [*WRITERS.values()]
# Nothing is cached, because no program is run twice.
ENVIRONMENT = {**os.environ, "TYPHON_CACHE_DIR": "/dev/null"}


class Stop(BaseException):
    """Typhon must stop here too. Python can still run some `finally` after this, so `first` keeps
    the state at the first stop."""

    first: tuple[str, str, list[tuple[int, str]]] | None = None

    def __init__(self, reason: str):
        frames = [(frame.f_code, line) for frame, line in traceback.walk_stack(sys._getframe())]
        seen = [(line, code.co_name) for code, line in reversed(frames) if code.co_filename == "<fuzz>"]
        Stop.first = Stop.first or (sys.stdout.getvalue(), f"Stop: {reason}", seen)


class Slow(BaseException):
    pass


def small[T](value: T) -> T:
    """Gives up on huge numbers, which only take time."""
    if type(value) is int and value.bit_length() > 100_000:
        raise Slow
    return value


def power(base, exponent, literal):
    if not literal and isinstance(base, int) and isinstance(exponent, int):
        if exponent < 0 and base:
            raise Stop("negative power")
        if base.bit_length() * exponent > 100_000 and abs(base) > 1:
            raise Slow
    try:
        value = base**exponent
    except OverflowError as error:
        # Python tried to compute a complex number.
        raise Stop("complex") if "complex" in str(error) else error
    if type(value) is complex and complex not in (type(base), type(exponent)):
        raise Stop("complex")
    return value


def times(left, right):
    for value, count in ((left, right), (right, left)):
        if isinstance(value, (str, bytes, list, tuple)) and isinstance(count, int) and len(value) * count > 100_000:
            raise Slow
    return small(left * right)


def shift(value, places):
    if value and places > 100_000:
        raise Slow
    return value << places


class Watch(ast.NodeTransformer):
    """Passes every operation that could take too long through one of the functions above."""

    def wrap(self, name: str, node: ast.expr, *args: ast.expr) -> ast.expr:
        return ast.copy_location(ast.Call(ast.Name(name, ast.Load()), list(args), []), node)

    def binary(self, node: ast.expr, op: ast.operator, left: ast.expr, right: ast.expr) -> ast.expr:
        if isinstance(op, ast.Pow):
            literal = isinstance(right, ast.UnaryOp) and type(getattr(right.operand, "value", None)) is int
            return self.wrap("power", node, self.visit(left), self.visit(right), ast.Constant(literal))
        if isinstance(op, ast.LShift):
            return self.wrap("shift", node, self.visit(left), self.visit(right))
        if isinstance(op, ast.Mult):
            return self.wrap("times", node, self.visit(left), self.visit(right))
        return ast.copy_location(ast.BinOp(self.visit(left), op, self.visit(right)), node)

    def visit_BinOp(self, node: ast.BinOp) -> ast.expr:
        return self.binary(node, node.op, node.left, node.right)

    def visit_AugAssign(self, node: ast.AugAssign) -> ast.stmt:
        if not isinstance(node.target, ast.Name) or not isinstance(node.op, (ast.Mult, ast.LShift, ast.Pow)):
            # `+=` on a list keeps the same list.
            return self.generic_visit(node)
        old = ast.copy_location(ast.Name(node.target.id, ast.Load()), node.target)
        value = self.binary(node, node.op, old, node.value)
        return ast.copy_location(ast.Assign([node.target], value), node)


def give_up_later(seconds: float) -> None:
    """Ends a program in this process with `Slow` after this time, or when it needs too much memory."""
    end = time.monotonic() + seconds

    def look(*_) -> None:
        if time.monotonic() > end or memory_of(os.getpid()) > MEMORY:
            raise Slow

    signal.signal(signal.SIGALRM, look)
    signal.setitimer(signal.ITIMER_REAL, 0.02, 0.02)


def python(code: str, watched: bool) -> tuple[str, str, list[tuple[int, str]]]:
    """The output of the program, how it ended, and the traceback."""
    tree = ast.parse(code)
    if watched:
        tree = ast.fix_missing_locations(Watch().visit(tree))
    names = {"__name__": "__main__", "times": times, "power": power, "shift": shift}
    out, end, trace = io.StringIO(), "", []
    Stop.first = None
    try:
        with redirect_stdout(out):
            exec(compile(tree, "<fuzz>", "exec"), names)
    except Stop:
        pass
    except Exception as error:
        end = f"{type(error).__name__}: {error}" if str(error) else type(error).__name__
        trace = places(error)
    return Stop.first or (out.getvalue(), end, trace)


def places(error: BaseException | None, seen: tuple[BaseException, ...] = ()) -> list[tuple[int, str]]:
    """The places in the traceback, after those of the exceptions that led to this one."""
    if error is None or error in seen:
        return []
    before = error.__cause__ or (None if error.__suppress_context__ else error.__context__)
    frames = [(frame.f_code, line) for frame, line in traceback.walk_tb(error.__traceback__)]
    return places(before, (*seen, error)) + [
        (line, code.co_name) for code, line in frames if code.co_filename == "<fuzz>"
    ]


def one(seed: int) -> tuple[str, str]:
    """Runs one program both ways. Returns what happened, and a report if they differ."""
    code = CHOSEN[seed % len(CHOSEN)](seed).program()
    try:
        give_up_later(2)
        out, end, trace = python(code, True)
        if not end.startswith("Stop"):
            plain = python(code, False)
            if plain != (out, end, trace):
                # Python computes a constant like `1e300 * 1e300 * 0.0` once, and the watched copy
                # computes it each time. A list finds a NaN only if it is the same object.
                return "unclear", ""
    except Slow:
        return "slow", ""
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder) / "program.py"
        file.write_text(code)
        commands = [[TYPHON, "run", file]]
        if BUILD:
            built = Path(folder) / "program"
            made = run([TYPHON, "build", file, "-o", built], 60)
            if made.returncode == 2:
                commands = [[TYPHON, "check", file]]
            elif made.returncode:
                return "different", f"seed {seed}: {made.stderr}\n{code}"
            else:
                commands.append([built])
        for command in commands:
            result = run(command, 20, env=ENVIRONMENT)
            kind, report = compare(seed, code, result, out, end, trace)
            if report:
                break
    return kind, report


def compare(seed: int, code: str, result, out: str, end: str, trace: list[tuple[int, str]]) -> tuple[str, str]:
    ours: list[tuple[int, str]] = []
    frames = r'^  (?:File ".*", line (\d+), in (.+)|\[Previous line repeated (\d+) more times?\])$'
    for line, name, more in re.findall(frames, result.stderr, re.M):
        ours += [ours[-1]] * int(more) if more else [(int(line), name)]
    last = result.stderr.strip().splitlines()[-1] if result.stderr else ""
    if end == "Stop: negative power" and not (result.returncode == 3 and result.stdout == out):
        # Typhon can see that some of these are always a float, and goes on like Python.
        out, end, trace = python(code, False)
        if result.returncode == 3 and "to a negative power" in last and out.startswith(result.stdout):
            return "stopped", ""
    if end.startswith("Stop"):
        kind, same_end = "stopped", result.returncode == 3 and end.removeprefix("Stop: ") in last
        ours = ours[-len(trace) :]  # Typhon also shows an exception that was being handled.
    else:
        kind = "raised" if end else "finished"
        same_end = result.returncode == bool(end) and last == end
    if result.stdout == out and same_end and ours == trace:
        return kind, ""
    refused = re.findall(r"^error\[(\w+)\]", result.stderr, re.M)
    # `cycle([])` has no items that say which type it returns.
    empty = len(re.findall(r"nothing says what `T` of `(?:cycle|deque|Counter)` is here", result.stderr))
    if empty and refused.count("E0204") == empty:
        return "refused", ""
    # Powers that Typhon never supports are reported before the program starts.
    powers = re.findall(
        r"^error\[E0901\]: (?:this power is a complex number|an int to a negative power)", result.stderr, re.M
    )
    if len(powers) == refused.count("E0901"):
        refused = [code for code in refused if code != "E0901"] or ["E0402"] * bool(powers)
    if result.returncode == 2 and refused and {*refused} <= {"E0206", "E0402"}:
        # A test for `None` before a loop doesn't always count inside of it. And code that is
        # reported to always fail has to fail in Python too.
        wrong = judge(Path(result.args[2]))[1] if "E0402" in refused else []
        return ("different", f"seed {seed}: {wrong}\n{code}") if wrong else ("refused", "")
    if result.returncode == 2 and "E0901" in refused and {*refused} <= {"E0206", "E0402", "E0901"}:
        # These reasons are counted and printed at the end.
        return "unsupported", re.findall(r"^error\[E0901\]: (.*)", result.stderr, re.M)[0]
    if result.returncode == 2 and refused and CHOSEN[seed % len(CHOSEN)] is WRITERS["--unions"]:
        # These programs mix types more freely than the checker allows.
        return "rejected", re.findall(r"^error\[(?!E0206|E0402|E0901)(E\d+\]: .*)", result.stderr, re.M)[0]
    late = re.findall(r"^error\[E0301\]: `[^`]*` uses `[^`]*`, which might not be set yet", result.stderr, re.M)
    if result.returncode == 2 and late and len(late) + refused.count("E0402") == len(refused):
        # Any function of this type could be called there, even one that is only created later.
        return "unsure", ""
    if result.returncode == 3 and re.search(LIMITS, last) and out.startswith(result.stdout):
        return "limited", ""
    if end.startswith("RecursionError") and last.startswith("RecursionError") and out == result.stdout:
        return kind, ""
    report = f"seed {seed}: {Path(result.args[0]).name}, exit {result.returncode}\n--- program\n{code}--- Python: {end} {trace}\n{out}"
    return "different", f"{report}--- Typhon: {ours}\n{result.stdout}{result.stderr}"


def main() -> None:
    numbers = [arg for arg in sys.argv[1:] if arg[0] != "-"]
    seconds = float(numbers[0]) if numbers else 20
    first = int(numbers[1]) if len(numbers) > 1 else random.randrange(10**9)
    counts: dict[str, int] = {}
    until = time.monotonic() + seconds
    shown, most, missing = 0, int(os.environ.get("SHOWN", 3)), Counter()
    with Pool(int(os.environ.get("JOBS", os.cpu_count() or 1))) as pool:
        for kind, report in batches(pool, first, until):
            counts[kind] = counts.get(kind, 0) + 1
            if kind in ("unsupported", "rejected"):
                missing[re.sub("`[^`]*`", "`…`", report)] += 1
            elif report and shown < most:
                shown += 1
                print(report, "\n")
    for what, count in missing.most_common(12):
        print(f"{count:5} × {what}")
    print(f"{sum(counts.values())} programs from seed {first}: {counts}")
    sys.exit("different" in counts)


def batches(pool, first: int, until: float):
    while time.monotonic() < until:
        yield from pool.imap_unordered(one, range(first, first + 400), 10)
        first += 400


if __name__ == "__main__":
    main()
