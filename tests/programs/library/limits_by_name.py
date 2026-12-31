"""A limit with a name, and a `max` that chooses another one than the highest."""

import sys

LIMIT = 10**6


def put(LIMIT: int) -> None:
    try:
        sys.setrecursionlimit(LIMIT)
    except Exception as error:
        print(type(error).__name__, error)
    print(sys.getrecursionlimit())


def lowest(limit: int) -> None:
    sys.setrecursionlimit(max(sys.getrecursionlimit(), limit, key=lambda one: -one))
    print(sys.getrecursionlimit())


def deep(count: int) -> None:
    if count > 0:
        return deep(count - 1)
    sys.setrecursionlimit(LIMIT)
    put(LIMIT)
    lowest(900)
    put(7)
    put(13)


deep(5)
