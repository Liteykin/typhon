"""One call too many outside of any `try`, in a program that handles that elsewhere."""

import sys


def down(n: int) -> int:
    return 0 if n == 0 else down(n - 1) + 1


try:
    down(5000)
except RecursionError as error:
    print(error)
sys.setrecursionlimit(100)
print(down(90))
print(down(200))
