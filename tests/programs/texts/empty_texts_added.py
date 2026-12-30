"""An empty text that only this program made is added to itself, and to others."""

import sys


def made(times: int) -> str:
    return ("x" * times).upper()


for times in range(len(sys.argv) - 1, 3):
    a = made(times)
    b = a + a
    print(times, len(b), repr((b + b)[:5]))
    c = made(times)
    c += c
    c += made(times)
    print(repr(c), repr(a), repr(b + "" + a))
