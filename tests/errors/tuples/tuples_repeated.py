"""Tuples that are repeated, sliced or joined, where the types depend on the count."""

import sys

n = len(sys.argv)
print((n, "a") * 2)
print((n, "a", 2.5)[n:])
print(sum([(1, "a"), (2, "b")], ()))
print(sum([(1, 2), (2, 3)]))
print(sum([(1, 2), (2, 3)], ("a",)))
print((1, 2) * 2.5)
print(max(True, 2))
