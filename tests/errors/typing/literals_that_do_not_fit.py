"""Values for a `Literal` that it doesn't have, on one of several ways."""

from typing import Literal

Mode = Literal["r", "w"]


class Box:
    kind: Literal["a", "b"]
    size: Literal[1, 2] = 1

    def __init__(self) -> None:
        self.kind = "a"


def f(x: Literal["a", "b"] | Literal[1]) -> Literal[True]:
    if x == "a":
        return True
    return False


def g(mode: Mode, flag: bool, text: str, box: Box) -> None:
    f("a" if flag else "b")
    f("a" if flag else "c")
    f(1 if flag else 2)
    f(text)
    f(box.kind)
    f(box.size)
    f(mode)
    box.kind = "c"
    box.size = 3
    box.kind = text
    if mode == "x":
        print("never")


g("r", True, "a", Box())
g("x", True, "a", Box())
