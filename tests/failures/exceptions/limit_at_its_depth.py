"""A limit for calls that is as deep as the function that sets it."""

import sys


def main() -> None:
    print("before")
    sys.setrecursionlimit(2)
    print("after")


main()
