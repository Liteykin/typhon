"""Ctrl+C stops what waits for a line at the console, and the line after it is there as usual."""

import signal
import sys
import time
from collections.abc import Callable

out = open(sys.argv[1], "w", encoding="utf-8")


def attempt(what: str, wait: Callable[[], object]) -> None:
    print("ready", file=out, flush=True)
    try:
        print(what, repr(wait()), file=out)
    except (KeyboardInterrupt, EOFError) as problem:
        print(what, type(problem).__name__, file=out)


def first_line() -> str:
    for line in sys.stdin:
        return line
    return "nothing"


print(signal.getsignal(signal.SIGINT) is signal.default_int_handler, file=out)
for _ in range(2):
    attempt("input", input)
    attempt("readline", sys.stdin.readline)
    attempt("for", first_line)
attempt("sleep", lambda: time.sleep(30))
attempt("end", input)
for _ in range(2):
    attempt("bytes", sys.stdin.buffer.readline)
print("ready", file=out, flush=True)
sys.stdin.buffer.readline()
