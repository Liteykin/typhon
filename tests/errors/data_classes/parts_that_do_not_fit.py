"""Named tuples and data classes with methods and fields that Python or this version refuses."""

from typing import NamedTuple


class Pair(NamedTuple):
    first: int
    second: str = "a"

    def swap(self) -> "Pair":
        return Pair(self.second, self.first)


class More(Pair):
    def total(self) -> int:
        return self.first + self.third


class Bad(NamedTuple):
    a: int = 1
    b: int


pair = Pair(1)
pair.first = 5
print(pair.third, pair[2], pair[0].upper(), pair == (1, "a"), pair < 5)
first, second, third = pair
print(Pair(1, 2), Pair(), Pair(1, "b", 3), Pair(second="a"), pair._replace(other=1))
