"""`%` with a format that only the running program knows."""

import sys

f = ["%*d|%c|%.3d|%-*.*f|%08.3d|%#.5x"][len(sys.argv) - 1]
print(f % (5, 3, "x", 7, 10, 2, 3.14159, 6, 255))


def shown(template: str, n: int) -> str:
    return template % (n, n)


for template in ("%d-%x", "%o %5d|", "%s%%%r"):
    print(shown(template, 30))
try:
    print(shown("%d", 1))
except TypeError as e:
    print(e)
