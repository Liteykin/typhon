# Later: BaseTestSuite FunctionTestCase IsolatedAsyncioTestCase TestLoader TestSuite TextTestResult TextTestRunner addModuleCleanup case defaultTestLoader doModuleCleanups enterModuleContext expectedFailure findTestCases getTestCaseNames installHandler loader makeSuite mock registerResult removeHandler removeResult result runner signals skip skipIf skipUnless suite util assertSequenceEqual(seq_type) main(buffer) main(catchbreak) main(durations) main(tb_locals) main(testLoader) main(testRunner) main(warnings)
# The tests themselves are a part of the program: `_unittest_tests` is made by the compiler.
import difflib
import os
import pprint
import re
import sys
import time
from collections.abc import Callable, Iterable, Sequence
from types import TracebackType
from typing import Any

def ErrorTrace(error: BaseException) -> str: ...
def ErrorForgets(error: BaseException, left: int) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

class SkipTest(Exception):
    __module__ = "unittest.case"

# What `addCleanup` got from the test that runs. A test case has no place for it itself.
_cleanups: list[Callable[[], object]] = []

class _Told:
    def __init__(self) -> None:
        self.run: _TestRun | None = None

_told = _Told()

class TestResult:
    __module__ = "unittest.result"

    def __init__(self) -> None:
        self.testsRun = 0
        self.failures: list[tuple[str, str]] = []
        self.errors: list[tuple[str, str]] = []
        self.skipped: list[tuple[str, str]] = []

    def wasSuccessful(self) -> bool:
        return not self.failures and not self.errors

class _TestRun:
    def __init__(self, verbosity: int, failfast: bool, names: list[str], patterns: list[str]) -> None:
        self.result = TestResult()
        self._shows_all = verbosity > 1
        self._shows_dots = verbosity == 1
        self._failfast = failfast
        self._names = names
        self._patterns = patterns
        self._is_stopped = False
        self._is_new_line = True
        self._name = ""
        self._count = 0
        self._class = ""
        self._is_broken = False
        self._start: Callable[[], object] | None = None
        self._starts = ""
        green, yellow, red, bold, reset = "", "", "", "", ""
        if _has_colors():
            green, yellow, red, bold, reset = "\033[32m", "\033[33m", "\033[31m", "\033[1;31m", "\033[0m"
        self._colors = (green, yellow, red, bold, reset)

    # Python makes a new object for each test, and `setUp` is what makes it.
    def test[T: TestCase, R](self, make: Callable[[], T], run: Callable[[T], R], name: str, owner: str,
                             about: str) -> None:
        if not self.begin(name, owner, about):
            return
        try:
            case = make()
        except BaseException as error:
            self.failed(error)
            self.end()
            return
        try:
            run(case)
        except BaseException as error:
            self.failed(error)
        try:
            case.tearDown()
        except BaseException as error:
            self.failed(error)
        self.end()

    # Only a test that somebody wants makes this run.
    def starts_class[R](self, run: Callable[[], R], owner: str) -> None:
        self._start = lambda: run()
        self._starts = owner

    def _enters_class(self, owner: str) -> None:
        self._class = owner
        self._is_broken = False
        start = self._start
        if start is not None and self._starts == owner:
            try:
                start()
            except BaseException as error:
                self._is_broken = True
                self._class_failed(f"setUpClass ({owner})", error)

    def ends_class[R](self, run: Callable[[], R], owner: str) -> None:
        if self._class == owner and not self._is_broken:
            try:
                run()
            except BaseException as error:
                self._class_failed(f"tearDownClass ({owner})", error)

    # Whether a test is one that somebody asked for. `owner` is its class: `__main__.TestShapes`.
    def wants(self, name: str, owner: str) -> bool:
        if self._is_stopped:
            return False
        whole = f"{owner}.{name}"
        if self._patterns and not any([_is_like(whole, pattern) for pattern in self._patterns]):
            return False
        short = owner[owner.find(".") + 1:]
        return not self._names or any([own == short or own == f"{short}.{name}" for own in self._names])

    def begin(self, name: str, owner: str, about: str) -> bool:
        if not self.wants(name, owner):
            return False
        if self._class != owner:
            self._enters_class(owner)
        if self._is_broken:
            return False
        _told.run = self
        self.result.testsRun += 1
        self._name = f"{name} ({owner}.{name})" + ("\n" + about if about else "")
        self._count = self._problems()
        if self._shows_all:
            _write(f"{self._name} ... ")
            self._is_new_line = False
        return True

    def _problems(self) -> int:
        return len(self.result.failures) + len(self.result.errors) + len(self.result.skipped)

    def _status(self, name: str, status: str, is_part: bool) -> None:
        if is_part or self._is_new_line:
            if not self._is_new_line:
                _write("\n")
            _write(("  " if is_part else "") + f"{name} ... ")
        _write(status + "\n")
        self._is_new_line = True

    # Something went wrong in this test, or in a part of it.
    def failed(self, error: BaseException, part: str = "", *, is_of_class: bool = False) -> None:
        if isinstance(error, KeyboardInterrupt):
            raise error
        green, yellow, red, bold, reset = self._colors
        name = self._name
        if part:
            first, _, about = name.partition("\n")
            name = f"{first} {part}" + ("\n" + about if about else "")
        if isinstance(error, SkipTest):
            self.result.skipped.append((name, str(error)))
            if self._shows_all:
                self._status(name, f"{yellow}skipped{reset} {str(error)!r}", part != "")
            elif self._shows_dots:
                _write(f"{yellow}s{reset}")
            return
        trace = ErrorTrace(error)
        is_failure = isinstance(error, AssertionError) and not is_of_class
        (self.result.failures if is_failure else self.result.errors).append((name, trace))
        self._is_stopped = self._is_stopped or self._failfast
        if self._shows_all:
            self._status(name, f"{red}{'FAIL' if is_failure else 'ERROR'}{reset}", part != "")
        elif self._shows_dots:
            _write(f"{red}{'F' if is_failure else 'E'}{reset}")

    # The same for something that all tests of a class need.
    def _class_failed(self, name: str, error: BaseException) -> None:
        self._name = name
        self._is_new_line = True
        self.failed(error, is_of_class=True)

    def end(self) -> None:
        while _cleanups:
            try:
                _cleanups.pop()()
            except BaseException as error:
                self.failed(error)
        if self._problems() == self._count:
            green, yellow, red, bold, reset = self._colors
            if self._shows_all:
                self._status(self._name, f"{green}ok{reset}", False)
            elif self._shows_dots:
                _write(f"{green}.{reset}")

    def report(self, seconds: float) -> None:
        green, yellow, red, bold, reset = self._colors
        if self._shows_dots or self._shows_all:
            _write("\n")
        for kind, problems in (("ERROR", self.result.errors), ("FAIL", self.result.failures)):
            for name, trace in problems:
                _write("=" * 70 + f"\n{red}{kind}{reset}{bold}: {name}{reset}\n" + "-" * 70 + f"\n{trace}\n")
        count, failed, errors = self.result.testsRun, len(self.result.failures), len(self.result.errors)
        skipped = len(self.result.skipped)
        _write("-" * 70 + f"\nRan {count} test{'' if count == 1 else 's'} in {seconds:.3f}s\n\n")
        more: list[str] = []
        if failed or errors:
            _write(f"{bold}FAILED{reset}")
            if failed:
                more.append(f"{bold}failures={failed}{reset}")
            if errors:
                more.append(f"{bold}errors={errors}{reset}")
        elif count == 0 and not skipped:
            _write(f"{yellow}NO TESTS RAN{reset}")
        else:
            _write(f"{green}OK{reset}")
        if skipped:
            more.append(f"{yellow}skipped={skipped}{reset}")
        _write(f" ({', '.join(more)})\n" if more else "\n")

def _write(text: str) -> None:
    sys.stderr.write(text)
    sys.stderr.flush()

def _has_colors() -> bool:
    try:
        return sys.stderr.isatty() and "NO_COLOR" not in os.environ and os.environ.get("TERM") != "dumb"
    except OSError:
        return False

# `-k` means a part of the name, or all of it if there is a `*`.
def _is_like(name: str, pattern: str) -> bool:
    if "*" not in pattern:
        return pattern in name
    first, *rest = pattern.split("*")
    if not name.startswith(first):
        return False
    at = len(first)
    for part in rest[:-1]:
        at = name.find(part, at)
        if at < 0:
            return False
        at += len(part)
    return name.endswith(rest[-1]) and at + len(rest[-1]) <= len(name)

class TestProgram:
    __module__ = "unittest.main"

    def __init__(self, module: str = "__main__", defaultTest: str | None = None, argv: list[str] | None = None, *,
                 exit: bool = True, verbosity: int = 1, failfast: bool | None = None) -> None:
        RefuseLater(module == "__main__", "`unittest.main` for another module than the one that runs is not supported yet")
        names: list[str] = []
        patterns: list[str] = []
        stops = failfast is True
        given = (sys.argv if argv is None else argv)[1:]
        at = 0
        while at < len(given):
            option = given[at]
            at += 1
            if option in ("-v", "--verbose"):
                verbosity = 2
            elif option in ("-q", "--quiet"):
                verbosity = 0
            elif option in ("-f", "--failfast") and failfast is None:
                stops = True
            elif option == "-k" and at < len(given):
                patterns.append(given[at])
                at += 1
            else:
                RefuseLater(option[:1] != "-", "this option of `unittest.main` is not supported yet")
                names.append(option)
        if not names and defaultTest is not None:
            names.append(defaultTest)
        RefuseLater(len(names) < 2, "`unittest.main` with more than one test is not supported yet")
        run = _TestRun(verbosity, stops, names, patterns)
        start = time.perf_counter()
        _unittest_tests(run)  # starts_class test ends_class
        run.report(time.perf_counter() - start)
        self.result = run.result
        if exit:
            if not run.result.wasSuccessful():
                sys.exit(1)
            sys.exit(5 if run.result.testsRun == 0 and not run.result.skipped else 0)

def main(module: str = "__main__", defaultTest: str | None = None, argv: list[str] | None = None, *, exit: bool = True,
         verbosity: int = 1, failfast: bool | None = None) -> TestProgram:
    return TestProgram(module, defaultTest, argv, exit=exit, verbosity=verbosity, failfast=failfast)

def _shortened(text: str, first: int, last: int) -> str:
    skipped = len(text) - first - last
    return f"{text[:first]}[{skipped} chars]{text[len(text) - last:]}" if skipped > 12 else text

# Both as texts of at most 80 letters, which still show where they differ.
def _both(a: str, b: str) -> tuple[str, str]:
    longest = max(len(a), len(b))
    if longest <= 80:
        return a, b
    same = 0
    while same < min(len(a), len(b)) and a[same] == b[same]:
        same += 1
    common = 80 - (longest - same + 5 + 12)
    if common > 5:
        prefix = _shortened(a[:same], 5, common)
        return prefix + a[same:], prefix + b[same:]
    prefix = _shortened(a[:same], 5, 5)
    return prefix + _shortened(a[same:], 41, 5), prefix + _shortened(b[same:], 41, 5)

def _with(msg: str | None, text: str) -> str:
    return text if msg is None else f"{text} : {msg}"

def _limited(text: str, diff: str, limit: int | None) -> str:
    if limit is None or len(diff) <= limit:
        return text + diff
    return text + f"\nDiff is {len(diff)} characters long. Set self.maxDiff to None to see it."

def _lines(a: str, b: str) -> str:
    return "\n" + "\n".join(difflib.ndiff(a.splitlines(), b.splitlines()))

def _items[A, B](kind: str, first: Sequence[A], second: Sequence[B], a: str, b: str, limit: int | None,
                 diff: str) -> str:
    short_a, short_b = _both(a, b)
    text = f"{kind.capitalize()}s differ: {short_a} != {short_b}\n"
    count, other = len(first), len(second)
    for i in range(min(count, other)):
        x, y = first[i], second[i]
        if x != y:
            short_x, short_y = _both(repr(x), repr(y))
            text += f"\nFirst differing element {i}:\n{short_x}\n{short_y}\n"
            break
    if count > other:
        text += f"\nFirst {kind} contains {count - other} additional elements.\n"
        text += f"First extra element {other}:\n{first[other]!r}\n"
    elif count < other:
        text += f"\nSecond {kind} contains {other - count} additional elements.\n"
        text += f"First extra element {count}:\n{second[count]!r}\n"
    return _limited(text, diff, limit)

def _difference[A, B](first: list[A], second: list[B], limit: int | None) -> str:
    diff = _lines(pprint.pformat(first), pprint.pformat(second))
    return _items("list", first, second, repr(first), repr(second), limit, diff)

def _difference[K, V, L, W](first: dict[K, V], second: dict[L, W], limit: int | None) -> str:
    a, b = _both(repr(first), repr(second))
    return _limited(f"{a} != {b}", _lines(pprint.pformat(first), pprint.pformat(second)), limit)

def _difference[A](first: set[A], second: set[A], limit: int | None) -> str:
    lines: list[str] = []
    only_first, only_second = first - second, second - first
    if only_first:
        lines.append("Items in the first set but not the second:")
        lines.extend([repr(item) for item in only_first])
    if only_second:
        lines.append("Items in the second set but not the first:")
        lines.extend([repr(item) for item in only_second])
    return "\n".join(lines)

def _difference(first: str, second: str, limit: int | None) -> str:
    a, b = _both(repr(first), repr(second))
    if len(first) > 65536 or len(second) > 65536:
        return f"{a} != {b}"
    old, new = first, second
    if first and second:
        if first[-1] != "\n" or second[-1] != "\n":
            old, new = old + "\n", new + "\n"
    elif second and second[-1] != "\n":
        new += "\n"
    elif first and first[-1] != "\n":
        old += "\n"
    diff = "\n" + "".join(difflib.ndiff(old.splitlines(True), new.splitlines(True)))
    return _limited(f"{a} != {b}", diff, limit)

def _difference[A, B](first: A, second: B, limit: int | None) -> str:
    if isinstance(first, str) and isinstance(second, str):
        return _difference(first, second, limit)
    if isinstance(first, tuple) and isinstance(second, tuple):
        diff = _lines(pprint.pformat(first), pprint.pformat(second))
        return _items("tuple", first, second, repr(first), repr(second), limit, diff)
    a, b = _both(repr(first), repr(second))
    return f"{a} != {b}"

class _Raises[E: BaseException]:
    def __init__(self, expected: type[E], pattern: str | None, msg: str | None, name: str = "") -> None:
        self.expected = expected
        self._pattern = pattern
        self._msg = msg
        self._name = name
        self._found: E | None = None

    @property
    def exception(self) -> E:
        found = self._found
        if found is None:
            raise AttributeError("'_AssertRaisesContext' object has no attribute 'exception'")
        return found

    def __enter__(self) -> _Raises[E]:
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None,
                 trace: TracebackType | None) -> bool:
        if error is None:
            by = f" by {self._name}" if self._name else ""
            raise AssertionError(_with(self._msg, f"{self.expected.__name__} not raised{by}"))
        if not isinstance(error, self.expected):
            return False
        ErrorForgets(error, 0)
        self._found = error
        pattern = self._pattern
        if pattern is not None and re.search(pattern, str(error)) is None:
            raise AssertionError(_with(self._msg, f'"{pattern}" does not match "{error}"'))
        return True

class _SubTest:
    def __init__(self, about: str) -> None:
        self._about = about

    def __enter__(self) -> None:
        pass

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None,
                 trace: TracebackType | None) -> bool:
        run = _told.run
        if error is None or run is None:
            return False
        run.failed(error, self._about)
        return True

class TestCase:
    __module__ = "unittest.case"

    maxDiff: int | None = 640
    longMessage: bool = True

    def tearDown(self) -> None:
        pass

    def fail(self, msg: str | None = None) -> None:
        raise AssertionError(msg)

    def skipTest(self, reason: str) -> None:
        raise SkipTest(reason)

    def subTest(self, msg: str | None = None, **params: Any) -> _SubTest:
        parts: list[str] = []
        if msg is not None:
            parts.append(f"[{msg}]")
        if params:
            parts.append(f"({', '.join([f'{name}={value!r}' for name, value in params.items()])})")
        return _SubTest(" ".join(parts) or "(<subtest>)")

    def addCleanup[R](self, function: Callable[[], R], /) -> None:
        _cleanups.append(lambda: function())

    def addCleanup[A, R](self, function: Callable[[A], R], a: A, /) -> None:
        _cleanups.append(lambda: function(a))

    def assertTrue[A](self, expr: A, msg: str | None = None) -> None:
        if not expr:
            raise AssertionError(_with(msg, f"{expr!r} is not true"))

    def assertFalse[A](self, expr: A, msg: str | None = None) -> None:
        if expr:
            raise AssertionError(_with(msg, f"{expr!r} is not false"))

    def assertEqual[A, B](self, first: A, second: B, msg: str | None = None) -> None:
        if not first == second:
            raise AssertionError(_with(msg, _difference(first, second, self.maxDiff)))

    def assertNotEqual[A, B](self, first: A, second: B, msg: str | None = None) -> None:
        if not first != second:
            raise AssertionError(_with(msg, f"{first!r} == {second!r}"))

    def assertListEqual[A, B](self, list1: list[A], list2: list[B], msg: str | None = None) -> None:
        if not list1 == list2:
            raise AssertionError(_with(msg, _difference(list1, list2, self.maxDiff)))

    def assertTupleEqual[A, B](self, tuple1: A, tuple2: B, msg: str | None = None) -> None:
        if not tuple1 == tuple2:
            raise AssertionError(_with(msg, _difference(tuple1, tuple2, self.maxDiff)))

    def assertSetEqual[A](self, set1: set[A], set2: set[A], msg: str | None = None) -> None:
        if not set1 == set2:
            raise AssertionError(_with(msg, _difference(set1, set2, self.maxDiff)))

    def assertDictEqual[K, V, L, W](self, d1: dict[K, V], d2: dict[L, W], msg: str | None = None) -> None:
        if not d1 == d2:
            raise AssertionError(_with(msg, _difference(d1, d2, self.maxDiff)))

    def assertMultiLineEqual(self, first: str, second: str, msg: str | None = None) -> None:
        if first != second:
            raise AssertionError(_with(msg, _difference(first, second, self.maxDiff)))

    def assertSequenceEqual[A, B](self, seq1: A, seq2: B, msg: str | None = None) -> None:
        a, b = [item for item in seq1], [item for item in seq2]
        if a != b:
            diff = _lines(pprint.pformat(seq1), pprint.pformat(seq2))
            raise AssertionError(_with(msg, _items("sequence", a, b, repr(seq1), repr(seq2), self.maxDiff, diff)))

    def assertCountEqual[A](self, first: Iterable[A], second: Iterable[A], msg: str | None = None) -> None:
        a, b = [item for item in first], [item for item in second]
        lines: list[str] = []
        seen: list[A] = []
        for item in a + b:
            if item not in seen:
                seen.append(item)
                if a.count(item) != b.count(item):
                    lines.append(f"First has {a.count(item)}, Second has {b.count(item)}:  {item!r}")
        if lines:
            text = _limited("Element counts were not equal:\n", "\n".join(lines), self.maxDiff)
            raise AssertionError(_with(msg, text))

    def assertAlmostEqual[A: (int, float), B: (int, float)](
        self, first: A, second: B, places: int | None = None, msg: str | None = None, delta: float | None = None
    ) -> None:
        if first == second:
            return
        if delta is not None and places is not None:
            raise TypeError("specify delta or places not both")
        diff = abs(first - second)
        if delta is not None:
            if diff <= delta:
                return
            text = f"{first!r} != {second!r} within {delta!r} delta ({diff!r} difference)"
        else:
            if round(diff, 7 if places is None else places) == 0:
                return
            text = f"{first!r} != {second!r} within {7 if places is None else places!r} places ({diff!r} difference)"
        raise AssertionError(_with(msg, text))

    def assertNotAlmostEqual[A: (int, float), B: (int, float)](
        self, first: A, second: B, places: int | None = None, msg: str | None = None, delta: float | None = None
    ) -> None:
        if delta is not None and places is not None:
            raise TypeError("specify delta or places not both")
        diff = abs(first - second)
        if delta is not None:
            if not first == second and diff > delta:
                return
            text = f"{first!r} == {second!r} within {delta!r} delta ({diff!r} difference)"
        else:
            if not first == second and round(diff, 7 if places is None else places) != 0:
                return
            text = f"{first!r} == {second!r} within {7 if places is None else places!r} places"
        raise AssertionError(_with(msg, text))

    def assertIn[A, B](self, member: A, container: B, msg: str | None = None) -> None:
        if member not in container:
            raise AssertionError(_with(msg, f"{member!r} not found in {container!r}"))

    def assertNotIn[A, B](self, member: A, container: B, msg: str | None = None) -> None:
        if member in container:
            raise AssertionError(_with(msg, f"{member!r} unexpectedly found in {container!r}"))

    def assertIs[A, B](self, expr1: A, expr2: B, msg: str | None = None) -> None:
        if expr1 is not expr2:
            raise AssertionError(_with(msg, f"{expr1!r} is not {expr2!r}"))

    def assertIsNot[A, B](self, expr1: A, expr2: B, msg: str | None = None) -> None:
        if expr1 is expr2:
            raise AssertionError(_with(msg, f"unexpectedly identical: {expr1!r}"))

    def assertIsNone[A](self, obj: A, msg: str | None = None) -> None:
        if obj is not None:
            raise AssertionError(_with(msg, f"{obj!r} is not None"))

    def assertIsNotNone[A](self, obj: A, msg: str | None = None) -> None:
        if obj is None:
            raise AssertionError(_with(msg, "unexpectedly None"))

    def assertLess[A, B](self, a: A, b: B, msg: str | None = None) -> None:
        if not a < b:
            raise AssertionError(_with(msg, f"{a!r} not less than {b!r}"))

    def assertLessEqual[A, B](self, a: A, b: B, msg: str | None = None) -> None:
        if not a <= b:
            raise AssertionError(_with(msg, f"{a!r} not less than or equal to {b!r}"))

    def assertGreater[A, B](self, a: A, b: B, msg: str | None = None) -> None:
        if not a > b:
            raise AssertionError(_with(msg, f"{a!r} not greater than {b!r}"))

    def assertGreaterEqual[A, B](self, a: A, b: B, msg: str | None = None) -> None:
        if not a >= b:
            raise AssertionError(_with(msg, f"{a!r} not greater than or equal to {b!r}"))

    def assertStartsWith(self, s: str, prefix: str, msg: str | None = None) -> None:
        if not s.startswith(prefix):
            raise AssertionError(_with(msg, f"{s!r} doesn't start with {prefix!r}"))

    def assertEndsWith(self, s: str, suffix: str, msg: str | None = None) -> None:
        if not s.endswith(suffix):
            raise AssertionError(_with(msg, f"{s!r} doesn't end with {suffix!r}"))

    def assertRegex(self, text: str, expected_regex: str, msg: str | None = None) -> None:
        if re.search(expected_regex, text) is None:
            raise AssertionError(_with(msg, f"Regex didn't match: {expected_regex!r} not found in {text!r}"))

    def assertNotRegex(self, text: str, unexpected_regex: str, msg: str | None = None) -> None:
        found = re.search(unexpected_regex, text)
        if found is not None:
            part = f"{text[found.start():found.end()]!r} matches {unexpected_regex!r} in {text!r}"
            raise AssertionError(_with(msg, f"Regex matched: {part}"))

    def assertRaises[E: BaseException](self, expected_exception: type[E], *, msg: str | None = None) -> _Raises[E]:
        return _Raises(expected_exception, None, msg)

    def assertRaises[E: BaseException, R](self, expected_exception: type[E], function: Callable[[], R], /) -> None:
        with _Raises(expected_exception, None, None, function.__name__):
            function()

    def assertRaises[E: BaseException, A, R](
        self, expected_exception: type[E], function: Callable[[A], R], a: A, /
    ) -> None:
        with _Raises(expected_exception, None, None, function.__name__):
            function(a)

    def assertRaises[E: BaseException, A, B, R](
        self, expected_exception: type[E], function: Callable[[A, B], R], a: A, b: B, /
    ) -> None:
        with _Raises(expected_exception, None, None, function.__name__):
            function(a, b)

    def assertRaises[E: BaseException, A, B, C, R](
        self, expected_exception: type[E], function: Callable[[A, B, C], R], a: A, b: B, c: C, /
    ) -> None:
        with _Raises(expected_exception, None, None, function.__name__):
            function(a, b, c)

    def assertRaisesRegex[E: BaseException](
        self, expected_exception: type[E], expected_regex: str, *, msg: str | None = None
    ) -> _Raises[E]:
        return _Raises(expected_exception, expected_regex, msg)
