"""Limits that are certainly too low for a function that not only the program calls."""

import sys


class Tree:
    def __len__(self) -> int:
        sys.setrecursionlimit(500)
        return 1


def put(limit: int) -> int:
    sys.setrecursionlimit(limit)
    return limit


class Settings:
    limit = put(3)


print(len(Tree()))
