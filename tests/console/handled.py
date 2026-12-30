"""A function for Ctrl+C runs while the program waits for a line, and then the program goes on waiting."""

import signal
import sys

out = open(sys.argv[1], "w", encoding="utf-8")


class Enough(Exception):
    pass


def count(number: int, frame: object) -> None:
    print("signal", number, file=out)
    print("ready", file=out, flush=True)


def stop(number: int, frame: object) -> None:
    raise Enough(f"signal {number}")


signal.signal(signal.SIGINT, count)
print("ready", file=out, flush=True)
print(repr(input()), file=out)
print("ready", file=out, flush=True)
print(repr(sys.stdin.readline()), file=out)
signal.signal(signal.SIGINT, stop)
print("ready", file=out, flush=True)
try:
    print(repr(input()), file=out)
except Enough as problem:
    print(problem, file=out)
print("ready", file=out, flush=True)
print(repr(input()), file=out)
print("ready", file=out, flush=True)
try:
    input()
except EOFError as problem:
    print(problem, file=out)
