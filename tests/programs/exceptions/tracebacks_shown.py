"""`traceback` with a traceback, and with an exception in three parts."""

import sys
import traceback


def deep(n: int) -> int:
    if n == 0:
        raise ValueError("deep")
    return deep(n - 1) + 1


def other() -> None:
    deep(len(sys.argv))


try:
    deep(6)
except ValueError as error:
    first = error
    trace = error.__traceback__
    traceback.print_tb(trace)
    traceback.print_tb(trace, 2)
    traceback.print_tb(trace, limit=-2, file=sys.stdout)
    for line in traceback.format_tb(trace):
        print(repr(line))
    print(traceback.format_tb(None))
try:
    other()
except ValueError as error:
    traceback.print_exception(type(error), error, trace, file=sys.stdout)
    traceback.print_exception(ValueError, error, None, file=sys.stdout)
    traceback.print_exception(None, first, error.__traceback__, 1, sys.stdout)
    traceback.print_exception(None, None, error.__traceback__, file=sys.stdout)
    traceback.print_exception(*sys.exc_info(), file=sys.stdout)
    print(traceback.format_exception(*sys.exc_info()))
