"""`getattr`, `setattr`, `hasattr` and `delattr` with names that only the run time knows."""

import sys


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    @property
    def total(self) -> int:
        return self.x + self.y


class Named(Point):
    label = "none"

    def __init__(self, x: int, y: int, name: str) -> None:
        super().__init__(x, y)
        self.name = name

    @property
    def both(self) -> str:
        return self.name + self.label

    @both.setter
    def both(self, text: str) -> None:
        self.name = text


def show(point: Point, names: list[str]) -> None:
    for name in names:
        try:
            print(name, hasattr(point, name), getattr(point, name, None), getattr(point, name))
        except AttributeError as error:
            print("failed:", error)


names = ["x", "y", "total", "name", "both", "label", "wrong"] + sys.argv[1:]
show(Point(1, 2), names)
show(Named(3, 4, "n"), names)
p = Named(5, 2**70, "p")
for name, value in [("x", 7), ("y", 2**80), ("total", 1), ("wrong", 2)]:
    try:
        if name != "wrong":
            setattr(p, name, value)
            print(p.x, p.y)
    except AttributeError as error:
        print("failed:", error)
for name in names:
    try:
        delattr(p, name)
        print("deleted", name, hasattr(p, name))
    except AttributeError as error:
        print("failed:", error)
total: int = 0
for name in ("x", "y"):
    total += getattr(Point(3, 4), name)
print(total)


class Slots:
    __slots__ = ("a", "b")

    def __init__(self) -> None:
        self.a = 1
        self.b = "b"


s = Slots()
for name in ["a", "b", "c"]:
    try:
        setattr(s, name, 5 if name != "b" else "text")
        print(getattr(s, name))
    except AttributeError as error:
        print("failed:", error)
