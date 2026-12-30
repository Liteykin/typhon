"""Methods that go over an enum, and own ones with the same names."""

from enum import Enum, StrEnum, IntEnum


class Color(Enum):
    RED = 1
    GREEN = 2


class Size(StrEnum):
    S = "s"
    L = "l"


class Rank(IntEnum):
    ONE = 1
    TWO = 2


class Log:
    def __init__(self) -> None:
        self.kinds: list[type[Color]] = []

    def update(self, kind: type[Color]) -> None:
        self.kinds.append(kind)

    def extend(self, kind: type[Color], n: int) -> int:
        return len(kind) + n

    def join(self, kind: type[Size]) -> str:
        return "/".join(kind)


log = Log()
log.update(Color)
print(log.extend(Color, 3), log.join(Size), len(log.kinds), log.kinds[0].__name__)
xs = [Color.GREEN]
xs.extend(Color)
xs += Color
xs[:1] = Color
s = {Color.RED}
s.update(Color)
t = {Rank.ONE}
t |= {*Rank}
print(xs, len(s), ", ".join(Size), t == set(Rank), s.issuperset(Color), s.isdisjoint(Color), s.difference(Color), s.intersection(Color) == s, s.symmetric_difference(Color), s.union(Color, Color) == s)
s.difference_update(Color)
s.intersection_update(Color)
s.symmetric_difference_update(Color)
print(len(s), max(Rank), min(Size), sum(Rank, 5), str.join("-", Size), len(frozenset(Size)))
