# Only on Unix: Windows has no timers.
"""A signal calls its function at once, even if the program waits for input. Then the program goes on waiting."""

import os
import signal
import sys
from collections.abc import Callable
from types import FrameType
from typing import Any

source, target = os.pipe()
os.dup2(source, 0)


class Enough(Exception):
    pass


def write(number: int, frame: FrameType | None) -> None:
    print("signal", signal.Signals(number).name)
    os.write(target, b"first\nsecond\n")


def give_up(number: int, frame: FrameType | None) -> None:
    raise Enough("nothing came")


def finish(number: int, frame: FrameType | None) -> None:
    os.close(target)


def soon(act: Callable[[int, FrameType | None], Any]) -> None:
    signal.signal(signal.SIGALRM, act)
    signal.setitimer(signal.ITIMER_REAL, 0.02)


def first_line() -> str:
    for line in sys.stdin:
        return line
    return "nothing"


def attempt(what: str, read: Callable[[], object]) -> None:
    for act in (give_up, write):
        try:
            soon(act)
            print(what, repr(read()), repr(sys.stdin.readline()))
        except Enough as problem:
            print(what, problem)


attempt("input", input)
attempt("readline", sys.stdin.readline)
attempt("for", first_line)
attempt("read", lambda: sys.stdin.read(6))
with open(source, "rb", closefd=False) as file:
    for act in (give_up, write):
        try:
            soon(act)
            print(file.readline(), file.read(3), file.peek()[:3], file.readline())
        except Enough as problem:
            print("bytes", problem)
    # What came before the signal stays.
    os.write(target, b"half")
    soon(write)
    print(file.readline(), file.readline())
    os.write(target, b"the end")
    soon(finish)
    print(file.read())
