"""An `__eq__` that says itself whether something is equal to `None`, for a value of several types."""

from typing import Any


class Empty:
    """Is equal to `None` and to all others of its class, and to nothing else."""

    def __eq__(self, other: object) -> bool:
        return other is None or isinstance(other, Empty)

    def __hash__(self) -> int:
        return 1


class Base:
    def __init__(self, n: int) -> None:
        self.n = n


class Strict(Base):
    """Only a class below the one that the types name has the method."""

    def __eq__(self, other: object) -> bool:
        if other is None:
            raise ValueError(f"{self.n} is asked about None")
        return isinstance(other, Strict) and other.n == self.n

    def __hash__(self) -> int:
        return self.n


class Loose(Base):
    """Is equal to `None`, which the class above it isn't."""

    def __eq__(self, other: object) -> bool:
        return other is None or isinstance(other, Loose)

    def __hash__(self) -> int:
        return 1


BASE = Base(1)


def empty(n: int) -> Empty | None:
    return None if n == 0 else Empty()


def named(n: int) -> Empty | str | None:
    return None if n == 0 else Empty() if n == 1 else "a"


def counted(n: int) -> int | str | Empty:
    return n if n < 2 else "a"


def base(n: int) -> Base | None:
    return None if n == 0 else Strict(n)


def base_or_text(n: int) -> Base | str | None:
    return None if n == 0 else Strict(n) if n < 3 else "a"


def loose(n: int) -> Base | None:
    return None if n == 0 else BASE if n == 1 else Loose(n)


def loose_or_number(n: int) -> Base | int | None:
    return None if n == 0 else BASE if n == 1 else Loose(n) if n == 2 else n


def whatever(n: int) -> Any:
    return None if n == 0 else Strict(n) if n < 3 else "a"


def compare() -> None:
    each = [(x, y) for x in range(2) for y in range(3)]
    print("equal", [empty(x) == named(y) for x, y in each], [named(y) == empty(x) for x, y in each])
    print("other", [empty(x) != named(y) for x, y in each], [named(y) != named(x) for x, y in each])
    print("parts", [(empty(x), 1) == (named(y), 1) for x, y in each], [(empty(x), 1) == (None, 1) for x in range(2)])
    print("lists", [[empty(x)] == [named(y)] for x, y in each], [{1: empty(x)} == {1: named(y)} for x, y in each])


def look() -> None:
    each = [(x, y) for x in range(2) for y in range(3)]
    print("in", [empty(x) in [named(y)] for x, y in each], [named(y) in [empty(x)] for x, y in each])
    print("tuple", [empty(x) in (named(y), 7) for x, y in each], [None in (named(y), 7) for y in range(3)])
    print("count", [[named(y)].count(empty(x)) for x, y in each], [[empty(x)].count(None) for x in range(2)])
    print("number", [Empty() in [counted(n)] for n in range(3)], [empty(1) in {1: named(n)}.values() for n in range(3)])


def below() -> None:
    """Only the class of the object says who is asked."""
    for x in range(3):
        each = range(4)
        print("below", [loose(x) == loose_or_number(y) for y in each], [loose_or_number(y) != loose(x) for y in each])
        print("inside", [loose(x) in [loose_or_number(y)] for y in each], None in (loose(x), 7), [loose(x)].count(None))


def fail() -> None:
    """What the method raises gets out of every comparison."""
    for x in range(3):
        for y in range(3):
            for kind in range(6):
                try:
                    match kind:
                        case 0:
                            print(x, y, base(x) == base_or_text(y), base_or_text(y) == base(x))
                        case 1:
                            print(x, y, base_or_text(x) == base_or_text(y))
                        case 2:
                            print(x, y, whatever(x) == whatever(y), base(x) == whatever(y))
                        case 3:
                            print(x, y, (base(x), 1) == (base_or_text(y), 1), None in (base(x), 7))
                        case 4:
                            print(x, y, base(x) in [base_or_text(y)], base_or_text(y) in [base(x)])
                        case _:
                            print(x, y, None in [base(x)], [base_or_text(y)].count(None))
                except ValueError as error:
                    print(x, y, kind, error)


compare()
look()
below()
fail()
