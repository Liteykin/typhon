"""A list of a class as a `Sequence` of the class above it, while it changes and loses its objects."""

import sys
from collections.abc import Callable, Iterable, Sequence


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size

    def name(self) -> str:
        return f"shape{self.size}"


class Box(Shape):
    def name(self) -> str:
        return f"box{self.size}"


def seen(shapes: Sequence[Shape], boxes: list[Box], times: int) -> str:
    out = ""
    for i in range(times):
        out += shapes[0].name()
        boxes[0] = Box(i + 10)
        out += shapes[0].name() + str(len(shapes))
        boxes.append(Box(i))
        out += str(len(shapes)) + shapes[-1].name() + " "
    return out


def kept(shapes: Sequence[Shape], boxes: list[Box]) -> str:
    first = shapes[0]
    boxes.clear()
    more = [Box(77), Box(78)]
    return first.name() + str(len(shapes)) + str(len(more))


def each(shapes: Iterable[Shape], boxes: list[Box]) -> list[str]:
    out: list[str] = []
    for shape in shapes:
        if len(boxes) < 6:
            boxes.append(Box(len(boxes) + 50))
        out.append(shape.name())
        boxes[-1] = Box(shape.size + 1)
    return out


class Plus:
    def __init__(self, by: int) -> None:
        self.by = by

    def __call__(self, x: int) -> int:
        return x + self.by


def calls(fs: Sequence[Callable[[int], int]], own: list[Plus], x: int) -> int:
    total = 0
    for i in range(len(fs)):
        total = total * 10 + fs[i](x)
        if i == 0:
            own.pop()
    return total + fs[0](x)


def gone(shapes: Sequence[Shape], boxes: list[Box], n: int) -> int:
    if n > 5:
        return gone(shapes, boxes, n - 1)
    if len(shapes) > n:
        boxes.clear()
        return shapes[n].size
    return -1


def popped(shapes: Sequence[Shape], boxes: list[Box], n: int) -> int:
    if n > 5:
        return popped(shapes, boxes, n - 1)
    total = 0
    for i in range(len(shapes)):
        total += shapes[i].size
        if i == 1:
            boxes.pop()
    return total


n = len(sys.argv)
both = [Box(n), Box(2)]
print(seen(both, both, 2 + n))
print(kept(both, both), len(both))
both = [Box(5), Box(6)]
print(each(both, both), [b.size for b in both])
for depth in range(4, 8):
    many = [Box(i + 100) for i in range(8)]
    try:
        print(gone(many, many, depth))
    except IndexError as error:
        print(error, len(many))
    many = [Box(i + 100) for i in range(8)]
    try:
        print(popped(many, many, depth))
    except IndexError as error:
        print(error, len(many))
plus = [Plus(1), Plus(n), Plus(3)]
try:
    print(calls(plus, plus, n))
except IndexError as error:
    print(error, len(plus))
