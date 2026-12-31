"""An `__eq__` that says yes to numbers and texts, or that somebody can notice, is asked about them
wherever two values are compared.
"""

import sys

n = len(sys.argv)


class Own:
    """Says no to everything else, and nobody can notice that."""

    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        if other is None or not isinstance(other, Own):
            return False
        return self.n == other.n

    def __hash__(self) -> int:
        return self.n


class Always(Own):
    def __eq__(self, other: object) -> bool:
        return True

    def __hash__(self) -> int:
        return self.n


class Never(Own):
    def __eq__(self, other: object) -> bool:
        return False

    def __hash__(self) -> int:
        return self.n


class Others(Own):
    def __eq__(self, other: object) -> bool:
        return not isinstance(other, Own)

    def __hash__(self) -> int:
        return self.n


class ByType(Own):
    def __eq__(self, other: object) -> bool:
        if type(other) is not type(self):
            return True
        return isinstance(other, ByType) and self.n == other.n

    def __hash__(self) -> int:
        return self.n


class Matched(Own):
    def __eq__(self, other: object) -> bool:
        match other:
            case Own(n=n):
                return self.n == n
            case _:
                return True

    def __hash__(self) -> int:
        return self.n


class Typed(Own):
    def __eq__(self, other: "Own | int | None") -> bool:
        return not isinstance(other, Own)

    def __hash__(self) -> int:
        return self.n


class Below(Own):
    def __eq__(self, other: object) -> bool:
        return super().__eq__(other) and isinstance(other, Below)

    def __hash__(self) -> int:
        return self.n


class Counted(Own):
    asked = 0

    def __eq__(self, other: object) -> bool:
        Counted.asked += 1
        if not isinstance(other, Own):
            return NotImplemented
        return self.n == other.n

    def __hash__(self) -> int:
        return self.n


class Loud(Own):
    def __eq__(self, other: object) -> bool:
        print("  asked", self.n, isinstance(other, Own))
        return isinstance(other, Own) and self.n == other.n

    def __hash__(self) -> int:
        return self.n


class Sure(Own):
    def __eq__(self, other: object) -> bool:
        assert isinstance(other, Own), "only its own"
        return self.n == other.n

    def __hash__(self) -> int:
        return self.n


class Strict(Own):
    def __eq__(self, other: object, strict: bool = False) -> bool:
        return not isinstance(other, Own) or not strict and self.n == other.n

    def __hash__(self) -> int:
        return self.n


type Some = Own | int | str | None


def compare(a: Own | int | None, b: Some) -> None:
    try:
        print(a == b, b == a, a != b, a in (b,), b in (a, 9), (1, a) == (1, b))
    except AssertionError as error:
        print("AssertionError:", error)


def inside(a: Some, b: Some) -> None:
    try:
        first, second = [a, 3], [b, 3]
        print(first == second, a in second, second.count(a), [first] == [second], {1: a} == {1: b})
        print(len({a, b}), {a: 1}.get(b), {a} == {b})
    except AssertionError as error:
        print("AssertionError:", error)


kinds = [Own, Always, Never, Others, ByType, Matched, Typed, Below, Counted, Loud, Sure, Strict]
for kind in kinds:
    print(kind.__name__)
    one = kind(n)
    for other in [one, kind(n), Own(n), n, "x", None]:
        compare(one, other)
        inside(one, other)
        inside(other, one)
    for number in [n, None]:
        compare(number, one)
print(Counted.asked)
