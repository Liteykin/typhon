"""Methods without `self`, attributes that aren't there or not always set, and wrong arguments."""

from dataclasses import dataclass


@dataclass
class Point:
    x: float = 0.0
    y: float

    def moved(by: float) -> Point:
        return Point(self.x + by)


class Counter:
    limit: int

    def __init__(self, start: int) -> None:
        if start > 0:
            self.count = start
        self.values = [start, 1.5]
        self.show()
        self.step = undefined

    def show(self) -> None:
        print(self.cuont)

    def late(self) -> None:
        self.other = 1

    def show(self) -> None:
        print(self.count)


p = Point(1, y=2.5, z=3.0)
p.x = 1
p.move(1.0)
counter = Counter()
print(counter, Counter.limit, counter < counter, counter.show)
