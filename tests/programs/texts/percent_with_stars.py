"""Formats with `%` that take their width from a value, letters by number, and least digits."""

import sys

n = len(sys.argv)
print("%c|%c|%5c|%-5c|" % (65 + n, "x", "y", "z"))
print("%*d|%-*d|%.*f|%*.*f|" % (5, n, 6, n, 3, 2.5, 8, 2, 3.14159))
print("%.3d|%8.3d|%-8.3d|%+.3d|%08.3d|%.0d|" % (n, n, -n, n, n, n))
print("%.5x|%#.5x|%#10.4o|%.4X" % (255, 255, 8, 171))
print("%.3i %.10u" % (7, 42))
w = -6
print("%*s|" % (w, "ab"))
try:
    print("%c" % "ab")
except TypeError as e:
    print(e)
try:
    print("%c" % -1)
except OverflowError as e:
    print(e)
