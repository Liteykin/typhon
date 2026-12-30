"""`Unpack` for the names that a function takes."""

from typing import TypedDict, Unpack


class Size(TypedDict):
    width: int


def show(**size: Unpack[Size]) -> None:
    print(size)


def keep(size: Unpack[Size]) -> None:
    print(size)


type Tree = list[Tree]
kind = Tree
show(width=1)
