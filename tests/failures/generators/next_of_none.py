"""`next` of a generator that has something only sometimes."""

import sys

n = len(sys.argv)
xs = [n, 2, 3]
print(next(x for x in xs if x > n + 1))
print(next(x for x in xs if x > n + 5))
