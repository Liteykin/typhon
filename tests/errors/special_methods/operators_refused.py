"""`+` where the side that Python asks first doesn't take the other one, and a class as an `Any`."""

from typing import Any


class C:
    def __add__(self, other: "C") -> str:
        return "C.add"


class D:
    def __radd__(self, other: C) -> str:
        return "D.radd"


class E:
    def __radd__(self, other: "E") -> str:
        return "E.radd"


print(C() + D())
print(E() + E())


def show(x: Any) -> str:
    return "%d" % x


# A class itself, and not one of its objects.
things: list[Any] = [1, C]
print(show(things[0]), f"{things[0]:q}")


def everything(x: object) -> bool:
    match x:
        case object():
            return isinstance(x, (int, object))
    return False
