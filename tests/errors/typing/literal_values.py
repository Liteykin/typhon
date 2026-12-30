"""A `Literal` takes the values that it names, and a message only shows some of them."""

from typing import Literal

Way = Literal["n", "e", "s", "w", "ne", "nw", "se", "sw", "up", "down"]


def go(way: Way, level: Literal[1, 2], raw: Literal[b"a"]) -> None:
    print(way, level, raw)


def pick(flag: bool, text: str) -> None:
    go("x", 3, b"b")
    go("n" if flag else "z", 1 if flag else 5, b"a")
    go(text, 1, b"a")
    way: Way = "n"
    if way == "q":
        print(way)
