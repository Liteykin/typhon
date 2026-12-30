"""Keys that have no hash, or none that is kept."""

from collections.abc import Callable
from dataclasses import dataclass


@dataclass
class Point:
    x: int


class Shape:
    def __eq__(self, other: object) -> bool:
        return True


def f() -> None: ...


def look(key: Callable[[], None], one: int | Point, other: tuple[int, list[int]]) -> None:
    calls: dict[Callable[[], None], int] = {key: 1}
    points = {one: 1}
    rows = {other}
    print(len(calls), len(points), len(rows))


look(f, 1, (1, [2]))
print({Point(1)}, {Shape(): 1}, {frozenset([1]): 2}, {(1, Point(2)): 3})
