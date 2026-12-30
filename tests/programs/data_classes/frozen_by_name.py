"""Nobody can change a field of a frozen data class, not even by its name."""
import sys
from dataclasses import FrozenInstanceError, dataclass


@dataclass(frozen=True)
class Point:
    x: int


@dataclass(frozen=True)
class Solid(Point):
    z: int = 0


@dataclass(frozen=True)
class Single:
    x: int


class Plain(Single):
    y: int = 0


def change(point: Point | Single, name: str) -> None:
    kind = type(point).__name__
    try:
        setattr(point, name, 3)
        print(kind, "has", name, getattr(point, name))
    except FrozenInstanceError as error:
        print(kind, error, error.args)
    try:
        delattr(point, name)
        print(kind, "lost", name)
    except AttributeError as error:
        print(kind, type(error).__name__, error)


for name in ("x", "z", "w"):
    change(Point(1), name)
    change(Solid(1, 2), name)
    change(Plain(1), name)
point = Point(len(sys.argv))
object.__setattr__(point, "x", 4)
print(point, isinstance(FrozenInstanceError("own"), AttributeError), repr(FrozenInstanceError("own")))
