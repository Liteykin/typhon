"""Notes of an exception that nobody catches."""

import sys


class Problem(Exception):
    pass


def work(count: int) -> int:
    try:
        return 10 // count
    except ZeroDivisionError as error:
        error.add_note(f"count was {count}")
        error.add_note("two\nlines")
        raise


error = ValueError("plain")
print(hasattr(error, "__notes__"), getattr(error, "__notes__", []))
error.add_note("one")
print(hasattr(error, "__notes__"), error.__notes__, getattr(error, "__notes__", []))
error.__notes__.append("more")
print(error.__notes__, len(error.__notes__))
error.__notes__ = ["other"]
error.add_note("last")
print(error.__notes__)
try:
    print(Problem("p").__notes__)
except AttributeError as missing:
    print(missing)
try:
    work(len(sys.argv) - 1)
except ZeroDivisionError as caught:
    print(caught, caught.__notes__)
    caught.add_note("outside")
    raise
