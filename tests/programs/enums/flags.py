"""Members of a `Flag` can be combined, and what comes out has the names of its parts."""

import sys
from enum import Flag, auto, unique


class Perm(Flag):
    """What somebody can do with a file."""

    R = auto()
    W = auto()
    X = auto()
    RW = R | W

    @property
    def is_harmless(self) -> bool:
        return not self & (Perm.W | Perm.X)

    def without(self, other: "Perm") -> "Perm":
        return self & ~other


@unique
class Odd(Flag):
    NOTHING = 0
    B = auto()
    D = 8
    E = auto()
    BD = B | D


class Turned(Flag):
    HIGH = 4
    LOW = 1
    MIDDLE = 2
    AGAIN = LOW
    ALL = ~0
    REST = ~LOW


def show(perm: Perm) -> str:
    return f"{perm} {perm!r} {perm.name} {perm.value} {len(perm)} {bool(perm)} {perm:>12}|"


def kind(perm: Perm) -> str:
    match perm:
        case Perm.R | Perm.W:
            return "one"
        case Perm.RW:
            return "both"
        case _:
            return "something else"


def tried(value: int) -> str:
    try:
        return repr(Odd(value))
    except ValueError as problem:
        return str(problem)


one = len(sys.argv)
given = Perm(one)
for perm in (given, Perm.RW, Perm.R | Perm.X, Perm.R | Perm.W | Perm.X, Perm(0), ~Perm.R, ~Perm(0)):
    print(show(perm), kind(perm), perm.is_harmless, perm.without(Perm.W))
print(Perm.R in Perm.RW, Perm.X in Perm.RW, Perm(0) in Perm.X, Perm.RW ^ Perm.R, Perm.RW & Perm.W)
print(list(Perm), len(Perm), [p.name for p in Perm], [p.value for p in ~Perm.W])
print(Perm["RW"], Perm.R.name.lower(), Perm.RW in Perm, Perm.RW not in Perm, given in Perm)
print(given == Perm.R, given is Perm.R, (given | Perm.W) is Perm.RW, given != Perm.W, hash(given) == hash(Perm.R))

given |= Perm.X
print(given)
given &= ~Perm.R
print(given)
given ^= Perm.RW
print(given, "yes" if given & Perm.R else "no", "yes" if given & Perm.X and given & Perm.W else "no")

for value in (0, one, 2, 8, 9, 16, 17, 24, 25, 32, -1, -26, -32, -33):
    print(value, tried(value))
print(list(Odd), len(Odd), list(Odd.BD), list(Odd.NOTHING), ~Odd.B, ~Odd.NOTHING, Odd.B & Odd.D)

print(list(Turned), Turned(7), Turned(6), Turned.AGAIN, Turned.REST, Turned.LOW | Turned.HIGH, list(Turned(5)))
print([part.name for part in Turned(3)], Turned.LOW | Turned.MIDDLE)

count: dict[Perm, int] = {}
for perm in [Perm.R, Perm.W, Perm.R | Perm.W, Perm.W | Perm.R, Perm.RW]:
    count[perm] = count.get(perm, 0) + 1
print(count, {Perm.R, Perm(one)} == {Perm.R})
try:
    print(Perm["RX"])
except KeyError as problem:
    print("no", problem)
