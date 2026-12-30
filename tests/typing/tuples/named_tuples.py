"""Methods and functions for a `NamedTuple` and a data class, with `_replace` and `replace`."""

from dataclasses import dataclass, replace
from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: int = 0

    def moved(self, by):
        return self._replace(x=self.x + by)


@dataclass(frozen=True)
class Config:
    name: str
    size: int = 3


def corners(points):
    xs = [p.x for p in points]
    ys = [y for _, y in points]
    return Point(min(xs), min(ys)), Point(max(xs), max(ys))


def bigger(config, by):
    return replace(config, size=config.size + by)


def spread(point):
    x, y = point
    return x - y


low, high = corners([Point(1, 2), Point(5), Point(-1, 7)])
print(low, high, spread(high), low.moved(4))
print(bigger(Config("a"), 2))
