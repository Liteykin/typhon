"""Members that are numbers or texts, with operators of their own."""

import sys
from enum import IntEnum, StrEnum, Enum


class Level(IntEnum):
    LOW = 1
    MID = 2
    HIGH = 3

    def __lt__(self, other: object) -> bool:
        if isinstance(other, Level):
            return self.value > other.value
        return NotImplemented


print(Level.LOW < Level.HIGH, Level.HIGH < Level.LOW, sorted(Level), min(Level), max(Level))
print(Level.LOW > Level.HIGH, Level.LOW <= Level.HIGH, Level.LOW >= Level.HIGH, Level.LOW == Level.LOW, Level.LOW == 1)
print(Level.LOW < 2, 2 > Level.LOW, 2 < Level.LOW, Level.LOW > 2, sorted([(Level.LOW, 1), (Level.HIGH, 0)]))
print(Level.LOW + 1, Level.HIGH - Level.LOW, {Level.LOW: 1}[Level.LOW], {1: 2}[Level.LOW])


class E(IntEnum):
    A = 1
    B = 2

    def __eq__(self, other: object) -> bool:
        return isinstance(other, E) and self.value == other.value

    def __hash__(self) -> int:
        return self.value


n = len(sys.argv)
print(E.A == E.A, E.A == E(n), E.A != E.B, E.A in [E.B, E.A], {E.A: 1}[E.A])
xs: list[object] = [1, E.A, E.B, "a"]
print(xs.index(E.A), xs.count(E.A), xs.count(1), E.A < E.B, sorted(E, reverse=True))


class T(StrEnum):
    A = "a"
    B = "b"

    def __eq__(self, other: object) -> bool:
        if isinstance(other, str):
            return str(self).lower() == str(other).lower()
        return False

    def __hash__(self) -> int:
        return hash(self.value)


print(T.A == "A", T.A == "b", "A" == T.A, T.A != "A", T.A == T.B, T.A in ["A"], T.B in ("x", "B"), T("a") is T.A)


class Sev(str, Enum):
    LOW = "low"
    HIGH = "high"

    def __lt__(self, other: "Sev") -> bool:
        order = list(Sev)
        return order.index(self) < order.index(other)

    def __gt__(self, other: "Sev") -> bool:
        order = list(Sev)
        return order.index(self) > order.index(other)


print(Sev.LOW < Sev.HIGH, Sev.LOW > Sev.HIGH, sorted([Sev.HIGH, Sev.LOW]), max(Sev), Sev.LOW <= Sev.HIGH)


class Num(IntEnum):
    ONE = 1
    TWO = 2

    def __add__(self, other: int) -> "Num":
        return Num((self.value + int(other) - 1) % 2 + 1)

    def __neg__(self) -> str:
        return "minus"

    def __bool__(self) -> bool:
        return self.value == 2

    def __len__(self) -> int:
        return 7

    def __contains__(self, item: int) -> bool:
        return item < self.value

    def __call__(self, x: int) -> int:
        return self.value * x

    def __getitem__(self, x: int) -> int:
        return self.value + x


print(Num.ONE + 1, Num.ONE + Num.TWO, 1 + Num.ONE, Num.TWO - 1, -Num.ONE, bool(Num.ONE), not Num.TWO, len(Num.ONE), 1 in Num.TWO, Num.TWO(4), Num.TWO[3], sum(Num, 0))
