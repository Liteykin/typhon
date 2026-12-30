"""Patterns of sequences for what isn't a list."""

from collections import UserList, deque


class Names(UserList[str]):
    pass


def anything(x: object) -> str:
    match x:
        case [1, *_]:
            return "one"
        case _:
            return "?"


def ring(x: deque[int]) -> str:
    match x:
        case [1, *_]:
            return "one"
        case _:
            return "?"


def names(x: Names) -> str:
    match x:
        case ["a", second]:
            return second
        case _:
            return "?"


print(anything(deque([1])), ring(deque([1])), names(Names(["a", "b"])))
