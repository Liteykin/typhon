"""Type parameters with defaults and options that Python or this version doesn't have."""

from typing import TypeVar, TypeVarTuple

B = TypeVar("B", other=1)
C = TypeVar("C", default=int)
D = TypeVar("D", bound=int, covariant=True)


def first[*Ts = int](*xs: *Ts) -> None:
    pass


class Box[T = int]:
    def __init__(self, value: T) -> None:
        self.value = value


def show(box: Box) -> None:
    print(box.value + "a")


show(Box(1))
