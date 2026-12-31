"""Small objects inside of functions: the same method of two equal ones is still not the same."""

from collections.abc import Callable
from dataclasses import dataclass
from typing import NamedTuple


class Place(NamedTuple):
    column: int
    row: int

    def total(self) -> int:
        return self.column + self.row


@dataclass(frozen=True)
class Step:
    size: int

    def double(self) -> int:
        return self.size * 2


def reader(places: dict[Place, str], start: Place) -> int:
    seen: set[Place] = set()

    def visit(place: Place) -> None:
        if place in places and place not in seen:
            seen.add(place)
            visit(Place(place.column + 1, place.row))

    visit(start)
    return len(seen)


print(reader({Place(1, 2): "a", Place(2, 2): "b"}, Place(1, 2)))
a, b = Place(1, 2), Place(1, 2)
print(a == b, a.total == a.total, a.total == b.total)
c, d = Step(3), Step(3)
print(c == d, c.double == c.double, c.double == d.double)
pair = (c, 1)
e = [c.double]
print(d.double in e, c.double in e)
f: dict[Callable[[], int], int] = {c.double: 1}
print(d.double in f, c.double in f)
