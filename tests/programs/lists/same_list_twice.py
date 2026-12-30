"""One list as two arguments of the same function, which changes it through one of them."""

import sys


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size


def changed(xs: list[int], own: list[int], n: int) -> int:
    total = 0
    if n > 3:
        print("much", n, len(own), own[-1], own[0], n * 2, n - 1, "more", n + 1)
        own.pop()
    for x in xs:
        total = total * 10 + x
    own[0] = 7
    for x in xs:
        total = total * 10 + x
    own.append(n)
    for x in xs:
        total = total * 10 + x
    return total


def emptied(xs: list[Shape | None], own: list[Shape | None], text: str) -> str:
    more = [*xs]
    for x in xs:
        text += "-" if x is None else str(x.size)
    own[0] = None
    for x, y in zip(xs, more):
        text += "-" if x is None else str(x.size)
        text += "-" if y is None else str(y.size)
    if len(text) > 100:
        print("long", len(text), text[0], text[-1], text[1:5], text.upper())
    text += " ".join("-" if x is None else str(x.size) for x in xs)
    return text


n = len(sys.argv)
for turn in range(3):
    ints = [n, turn, 3]
    print(changed(ints, ints, n), changed([1, 2], ints, n), ints)
    shapes: list[Shape | None] = [Shape(turn), Shape(n)]
    print(emptied(shapes, shapes, "a"), len(shapes))
