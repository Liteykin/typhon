"""`None` is equal to `None` in tuples too, whatever their items are otherwise."""

import enum
from fractions import Fraction


class Color(enum.Enum):
    RED = 1
    BLUE = 2


class Plain:
    pass


class Same:
    """Says for itself what it is equal to."""

    def __eq__(self, other: object) -> bool:
        return other is None or isinstance(other, int) and other == 1

    def __hash__(self) -> int:
        return 1


PLAIN = Plain()


def number(n: int) -> int | None:
    return None if n == 0 else n


def real(n: int) -> float | None:
    return None if n == 0 else n / 1


def text(n: int) -> str | None:
    return None if n == 0 else "a" * n


def color(n: int) -> Color | None:
    return None if n == 0 else Color(n)


def plain(n: int) -> Plain | None:
    return None if n == 0 else PLAIN if n == 1 else Plain()


def pair(n: int) -> tuple[int, int] | None:
    return None if n == 0 else (1, n)


def row(n: int) -> tuple[int, ...] | None:
    return None if n == 0 else (1, n)


def half(n: int) -> Fraction | None:
    return None if n == 0 else Fraction(n, 2)


def same(n: int) -> Same | None:
    return None if n == 0 else Same()


def wide(n: int) -> int | str | None:
    return None if n == 0 else n if n == 1 else "a"


def nothing() -> None:
    return None


def the_literal() -> None:
    for n in range(3):
        print(n, None in (number(n), real(n)), None in (text(n), 7), None in (color(n), 7), None in (plain(n), "z"))
        print(n, None in (pair(n), 7), None in (row(n), 7), None in (half(n), 7), None in (wide(n), 7.5))
        print(n, None not in (number(n), 7), None not in (plain(n), 7), nothing() in (text(n), 7))
        print(n, (number(n), 1) == (None, 1), (1, text(n)) != (1, None), (None, 1) == (pair(n), 1))
        print(n, (color(n), 1) == (None, 1), ((plain(n), 1), 2) == ((None, 1), 2), (None, n) == (wide(n), n))
        print(n, (number(n), 7).count(None), (7, number(n)).count(None))


def other_types() -> None:
    both = [(x, y) for x in range(3) for y in range(3)]
    print("text", [text(x) in (number(y), "aa") for x, y in both])
    print("number", [number(x) in (text(y), 2) for x, y in both], [number(x) in (real(y), 7) for x, y in both])
    print("pair", [pair(x) in (text(y), (1, 2)) for x, y in both], [pair(x) in (row(y), (1, 2)) for x, y in both])
    print("plain", [plain(x) in (color(y), PLAIN) for x, y in both], [plain(x) not in (plain(1), y) for x, y in both])
    print("union", [wide(x) in (number(y), 7) for x, y in both], [color(x) in (wide(y), Color.RED) for x, y in both])
    print("nested", [(text(x), 1) in ((number(y), 1), ("a", 1)) for x, y in both])
    print("where", [(number(y), text(y), 2).index(number(x)) for x, y in both if x == y or x == 2])


def own() -> None:
    print("own", [None in (same(n), 7) for n in range(2)], [(same(n), 1) == (None, 1) for n in range(2)])
    both = [(x, y) for x in range(2) for y in range(2)]
    print("mine", [text(x) in (same(y), "z") for x, y in both], [same(x) in (text(y), Same()) for x, y in both])


the_literal()
other_types()
own()
