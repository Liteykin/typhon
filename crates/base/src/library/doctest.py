# Later: COMPARISON_FLAGS DebugRunner DocFileSuite DocTest DocTestFailure DocTestFinder DocTestParser DocTestRunner DocTestSuite Example OutputChecker REPORTING_FLAGS REPORT_CDIFF REPORT_NDIFF REPORT_UDIFF UnexpectedException debug debug_src register_optionflag run_docstring_examples script_from_examples set_unittest_reportflags testfile testsource testmod(exclude_empty) testmod(extraglobs) testmod(globs) testmod(raise_on_error)
# The examples themselves are a part of the program: `_doctest_examples` is made by the compiler.
import os
import sys
from typing import Literal, NamedTuple

def ExampleStarts() -> None: ...
def ExampleEnds() -> str: ...
def ErrorLine(error: BaseException) -> str: ...
def ErrorTrace(error: BaseException) -> str: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

DONT_ACCEPT_TRUE_FOR_1 = 1
DONT_ACCEPT_BLANKLINE = 2
NORMALIZE_WHITESPACE = 4
ELLIPSIS = 8
SKIP = 16
IGNORE_EXCEPTION_DETAIL = 32
REPORT_ONLY_FIRST_FAILURE = 512
FAIL_FAST = 1024

# How many examples nobody ran, for each result. It has no place for that itself.
_skipped: dict[tuple[int, int], int] = {}

class TestResults(NamedTuple):
    failed: int
    attempted: int

    @property
    def skipped(self) -> int:
        return _skipped.get((self.failed, self.attempted), 0)

    def __repr__(self) -> str:
        more = f", skipped={self.skipped}" if self.skipped else ""
        return f"TestResults(failed={self.failed}, attempted={self.attempted}{more})"

def testmod(*, name: str | None = None, verbose: bool | None = None, report: bool = True,
            optionflags: int = 0) -> TestResults:
    run = _DocTestRun("__main__" if name is None else name, "-v" in sys.argv if verbose is None else verbose,
                      optionflags)
    _doctest_examples(run)
    return run.results(report)

def _doctest_show(value: Literal[None]) -> None:
    pass

def _doctest_show[T](value: T) -> None:
    if value is not None:
        print(repr(value))

def _indented(text: str) -> str:
    return "".join(["    " + line if line != "\n" else line for line in text.splitlines(True)])

def _items(count: int) -> str:
    return f"{count} item" if count == 1 else f"{count} items"

def _tests(count: int) -> str:
    return "test" if count == 1 else "tests"

def _as_ascii(text: str) -> str:
    if text.isascii():
        return text
    parts: list[str] = []
    for letter in text:
        code = ord(letter)
        if code < 128:
            parts.append(letter)
        elif code < 256:
            parts.append(f"\\x{code:02x}")
        elif code < 65536:
            parts.append(f"\\u{code:04x}")
        else:
            parts.append(f"\\U{code:08x}")
    return "".join(parts)

def _is_same(want: str, got: str, flags: int) -> bool:
    if got == want:
        return True
    got = _as_ascii(got)
    want = _as_ascii(want)
    if got == want:
        return True
    if not flags & DONT_ACCEPT_TRUE_FOR_1:
        if got == "True\n" and want == "1\n" or got == "False\n" and want == "0\n":
            return True
    if not flags & DONT_ACCEPT_BLANKLINE:
        want = "\n".join(["" if line.startswith("<BLANKLINE>") and not line[11:].strip() else line
                          for line in want.split("\n")])
        got = "\n".join(["" if not line.strip() else line for line in got.split("\n")])
        if got == want:
            return True
    if flags & NORMALIZE_WHITESPACE:
        got = " ".join(got.split())
        want = " ".join(want.split())
        if got == want:
            return True
    return flags & ELLIPSIS != 0 and _has_all(want, got)

def _has_all(want: str, got: str) -> bool:
    # Whether `...` in the first text can stand for something that makes it the second one.
    parts = want.split("...")
    if len(parts) == 1:
        return want == got
    first = 0
    last = len(parts)
    start = 0
    end = len(got)
    if parts[0]:
        if not got.startswith(parts[0]):
            return False
        start = len(parts[0])
        first = 1
    if parts[-1]:
        if not got.endswith(parts[-1]):
            return False
        end -= len(parts[-1])
        last -= 1
    if start > end:
        return False
    for part in parts[first:last]:
        start = got.find(part, start, end)
        if start < 0:
            return False
        start += len(part)
    return True

def _only_name(error: str) -> str:
    start = 0
    end = len(error)
    at = error.find("\n")
    if at >= 0:
        end = at
    at = error.find(":", 0, end)
    if at >= 0:
        end = at
    at = error.rfind(".", 0, end)
    if at >= 0:
        start = at + 1
    return error[start:end]

def _has_colors() -> bool:
    try:
        return sys.stdout.isatty() and "NO_COLOR" not in os.environ and os.environ.get("TERM") != "dumb"
    except OSError:
        return False

class _DocTestRun:
    def __init__(self, name: str, verbose: bool, flags: int) -> None:
        known = DONT_ACCEPT_TRUE_FOR_1 | DONT_ACCEPT_BLANKLINE | NORMALIZE_WHITESPACE | ELLIPSIS
        known |= IGNORE_EXCEPTION_DETAIL | REPORT_ONLY_FIRST_FAILURE
        RefuseLater(flags & ~known == 0, "this value for `optionflags` is not supported yet")
        self._name = name
        self._verbose = verbose
        self._usual = flags
        self._path = ""
        # The docstring of now, and its line.
        self._test = ""
        self._line = 0
        # How many of its examples failed, how many there were, and how many nobody ran.
        self._counts = [0, 0, 0]
        self._all: dict[str, tuple[int, int, int]] = {}
        # The example of now.
        self._at = 0
        self._source = ""
        self._want = ""
        self._flags = 0
        self._is_ruled_out = False

    def begin(self, path: str) -> None:
        self._path = path

    def test(self, name: str, line: int) -> None:
        self._keep()
        self._test = self._name + name
        self._line = line

    def _keep(self) -> None:
        if self._test:
            self._all[self._test] = (self._counts[0], self._counts[1], self._counts[2])
        self._counts = [0, 0, 0]

    def _is_quiet(self) -> bool:
        return self._flags & REPORT_ONLY_FIRST_FAILURE != 0 and self._counts[0] > 0

    def starts(self, line: int, source: str, want: str, on: int, off: int) -> None:
        self._counts[1] += 1
        self._at = line
        self._source = source
        self._want = want
        self._flags = (self._usual | on) & ~off
        self._is_ruled_out = False
        if self._verbose and not self._is_quiet():
            print("Trying:\n" + _indented(source), end="")
            print("Expecting:\n" + _indented(want) if want else "Expecting nothing\n", end="")
        ExampleStarts()

    def skips(self, line: int, source: str, want: str, on: int, off: int) -> None:
        self._counts[1] += 1
        self._counts[2] += 1

    def is_ruled_out(self) -> None:
        self._is_ruled_out = True

    def _got(self) -> str:
        got = ExampleEnds()
        return got + "\n" if got and not got.endswith("\n") else got

    def _works(self) -> None:
        if self._verbose and not self._is_quiet():
            print("ok")

    def _header(self) -> str:
        line = self._line + self._at + 1
        start = f"{'*' * 70}\nFile \"{self._path}\", line {line}, in {self._test}\nFailed example:\n"
        return start + _indented(self._source)

    def _differs(self, got: str) -> None:
        if not self._is_quiet():
            want = self._want
            if not self._flags & DONT_ACCEPT_BLANKLINE:
                lines = got.split("\n")
                last = lines.pop()
                got = "".join(["<BLANKLINE>\n" if not line.strip(" ") else line + "\n" for line in lines]) + last
            text = self._header()
            text += "Expected:\n" + _indented(want) if want else "Expected nothing\n"
            text += "Got:\n" + _indented(got) if got else "Got nothing\n"
            print(text, end="")
        self._counts[0] += 1

    def ends(self) -> None:
        got = self._got()
        if self._is_ruled_out or _is_same(self._want, got, self._flags):
            self._works()
        else:
            self._differs(got)

    def _trace(self, error: BaseException) -> str:
        return ErrorTrace(error).replace('File "<doctest __main__', f'File "<doctest {self._name}')

    def raises(self, error: BaseException, wanted: str) -> None:
        got = self._got()
        said = ErrorLine(error)
        works = _is_same(wanted, said, self._flags)
        if not works and self._flags & IGNORE_EXCEPTION_DETAIL:
            works = _is_same(_only_name(wanted), _only_name(said), self._flags)
        if works:
            self._works()
        else:
            self._differs(got + self._trace(error))

    def fails(self, error: BaseException) -> None:
        self._got()
        if not self._is_quiet():
            print(self._header() + "Exception raised:\n" + _indented(self._trace(error)), end="")
        self._counts[0] += 1

    def stops(self, error: BaseException, left: int) -> None:
        self.fails(error)
        if left:
            self._counts[1] += left
            self._counts[2] += left
            print(f"Not run, because they may need what this one sets: {left} more")

    def results(self, report: bool) -> TestResults:
        self._keep()
        failures = 0
        tries = 0
        skips = 0
        for failed, tried, skipped in self._all.values():
            failures += failed
            tries += tried
            skips += skipped
        if report:
            self._report(failures, tries, skips)
        _skipped[(failures, tries)] = skips
        return TestResults(failures, tries)

    def _report(self, failures: int, tries: int, skips: int) -> None:
        red, bold_red, green, bold_green, yellow, reset = "", "", "", "", "", ""
        if _has_colors():
            red, bold_red, green = "\x1b[31m", "\x1b[1;31m", "\x1b[32m"
            bold_green, yellow, reset = "\x1b[1;32m", "\x1b[33m", "\x1b[0m"
        without = [name for name, counts in self._all.items() if counts[1] == 0]
        passed = [(name, counts[1]) for name, counts in self._all.items() if counts[1] > 0 and counts[0] == 0]
        failed = [(name, counts) for name, counts in self._all.items() if counts[0] > 0]
        if self._verbose:
            if without:
                print(f"{_items(len(without))} had no tests:")
                for name in sorted(without):
                    print(f"    {name}")
            if passed:
                print(f"{green}{_items(len(passed))} passed all tests:{reset}")
                for name, count in sorted(passed):
                    print(f" {green}{count:3d} {_tests(count)} in {name}{reset}")
        if failed:
            print(f"{red}{'*' * 70}{reset}")
            print(f"{_items(len(failed))} had failures:")
            for name, counts in sorted(failed):
                print(f" {counts[0]:3d} of {counts[1]:3d} in {name}")
        if self._verbose:
            print(f"{tries} {_tests(tries)} in {_items(len(self._all))}.")
            more = f" and {red}{failures} failed{reset}" if failures else ""
            print(f"{green}{tries - failures} passed{reset}{more}.")
        if failures:
            text = f"{bold_red}***Test Failed*** {failures} failure{'' if failures == 1 else 's'}{reset}"
            if skips:
                text = f"{text} and {yellow}{skips} skipped {_tests(skips)}{reset}"
            print(f"{text}.")
        elif self._verbose:
            print(f"{bold_green}Test passed.{reset}")
