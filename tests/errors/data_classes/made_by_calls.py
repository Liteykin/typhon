"""`make_dataclass`, `fields` and `InitVar` with something that isn't written down."""

from collections.abc import Callable
from dataclasses import InitVar, dataclass, fields, is_dataclass, make_dataclass

names = ["a"]


class Base:
    pass


class Other:
    pass


A = make_dataclass("A", names)
B = make_dataclass("B", ["a b"])
C = make_dataclass("C", ["class", "1a"])
D = make_dataclass("D", ["a"], bases=())
E = make_dataclass("E", ["a"], bases=(Base, Other))
F = make_dataclass("F", [("a",)])


def f() -> None:
    G = make_dataclass("G", ["a"])


@dataclass
class Later:
    first: InitVar
    second: int = 1


@dataclass
class Without:
    second: int = 1
    third: str


@dataclass
class Point:
    x: int


print(fields())
print(fields(Point, 1))
print(is_dataclass(*[Point]))
print(fields(class_or_instance=Point))
