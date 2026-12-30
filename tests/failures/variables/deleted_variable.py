"""A variable that only some paths delete."""

import sys


def last(xs: list[int]) -> int:
    for x in xs:
        print(x)
    del x
    return len(xs)


print(last([1, 2]))
print(last([1][len(sys.argv):]))
