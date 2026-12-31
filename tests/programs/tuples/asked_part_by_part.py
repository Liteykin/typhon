"""`in` and `index` of a tuple ask nothing after the first part that is equal, which an `__eq__` can
notice.
"""

import sys

n = len(sys.argv)


class Sure:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        print("  asked", self.n)
        assert isinstance(other, Sure)
        return self.n == other.n


def look(a: Sure | None, b: Sure | None) -> None:
    print(None in (a, b), None not in (a, b))
    print(a in (b, None), a in (None, b), a in (a, b), a in (b, b, a))


def find(a: Sure, b: Sure, c: Sure) -> None:
    print(a in (b, c), (b, c, a).index(a), (a, b).index(a), (a, b, a).count(a))
    try:
        print((b, c).index(a))
    except ValueError as error:
        print(error)


def inside(a: Sure, b: Sure) -> None:
    print((1, a) in ((2, b), (1, a), (1, b)), [a] in ([b], [a], [b]))


for a, b in [(None, None), (None, Sure(n)), (Sure(n), None), (Sure(n), Sure(2))]:
    try:
        look(a, b)
    except AssertionError:
        print("AssertionError")
find(Sure(n), Sure(n), Sure(n))
find(Sure(n), Sure(2), Sure(3))
inside(Sure(n), Sure(2))


class Quiet:
    """Nobody can notice that it is asked."""

    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Quiet) and self.n == other.n


def quiet(a: Quiet, b: Quiet, c: Quiet | None) -> None:
    print(a in (b, c), a not in (b, c), c in (a, b), None in (a, c), (b, c, a).index(a), (a, b, c).count(c))


quiet(Quiet(n), Quiet(2), Quiet(3))
quiet(Quiet(n), Quiet(2), Quiet(n))
quiet(Quiet(n), Quiet(n), None)


class Unequal:
    """The same one is found in a tuple, even though it isn't equal to itself."""

    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Unequal) and self.n == other.n and self.n > 5


def unequal(a: Unequal | int, b: Unequal, c: Unequal | int | None) -> None:
    print(a == b, a in (b, 7), a in (7, b), a in (c, b), (b, c, 1).count(a), (a, b) == (b, a), [a, 1] == [b, 1])


small, large = Unequal(n), Unequal(9)
for a in [small, large, 7]:
    for b in [small, large]:
        unequal(a, b, small)
        unequal(a, b, None)
