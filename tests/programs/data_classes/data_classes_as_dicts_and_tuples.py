"""`asdict` and `astuple` with enums, named tuples, plain objects and classes below each other."""

import dataclasses
import enum
from collections import defaultdict
from dataclasses import KW_ONLY, asdict, astuple, dataclass, field
from typing import ClassVar, NamedTuple


class Color(enum.Enum):
    RED = 1
    BLUE = 2


class Spot(NamedTuple):
    x: int
    y: float


@dataclass(frozen=True)
class Key:
    name: str
    number: int


@dataclass
class A:
    a: int
    k: Key


@dataclass
class B:
    b: str


class Plain:
    def __init__(self, n: int) -> None:
        self.n = n
        self.inner = [n]


@dataclass
class Mixed:
    both: A | B
    several: list[A | B | int | None]
    rows: list[list[int]]
    color: Color
    spot: Spot
    names: set[str]
    either: int | list[A] | None
    number: int | float
    deep: dict[str, list[dict[int, A]]]
    maybe: list[A] | None
    count: ClassVar[int] = 3
    _: KW_ONLY
    last: tuple[A, B | None, list[B]]
    __secret: int = 4


@dataclass
class Rows:
    rows: list[list[int]]


@dataclass
class Holder:
    plain: Plain
    by_color: dict[Color, Plain]


@dataclass
class Empty:
    pass


@dataclass
class Base:
    x: int
    z: int = 5


@dataclass
class Down(Base):
    y: str = "y"
    x: int = 7


class Below(Down):
    def __init__(self) -> None:
        super().__init__(1)
        self.extra = 2


@dataclass
class Box[T]:
    item: T
    items: list[T] = field(default_factory=list)


@dataclass
class Counted:
    x: int
    total = 0
    twice: int = field(init=False, repr=False)

    def __post_init__(self) -> None:
        self.twice = self.x * 2
        self.total = 8


k = Key("k", 1)
a = A(1, k)
row = [1]
m = Mixed(
    a,
    [a, B("b"), 5, None],
    [row, row],
    Color.BLUE,
    Spot(1, 2.5),
    {"n"},
    [a],
    2.5,
    {"d": [{1: a}]},
    None,
    last=(a, None, [B("z")]),
)
d = asdict(m)
print(d)
rows = dataclasses.asdict(Rows([row, row]))["rows"]
rows[0].append(2)
print(rows, row, rows[0] is rows[1])
kept = Holder(Plain(3), {Color.RED: Plain(4)})
plain = asdict(kept)["plain"]
print(isinstance(plain, Plain), plain is kept.plain)
print(astuple(kept)[0].inner is kept.plain.inner, astuple(kept)[1][Color.RED].n)
t = astuple(m)
print(t)
print(t[2][0] is t[2][1], t[0], t[1])
m.both = B("x")
m.either = 3
m.maybe = [a]
t = astuple(m)
print(t[0], t[6], t[7], t[9])
print(asdict(Empty()), astuple(Empty()))
print(asdict(Below()), astuple(Below()))
print(asdict(Box(1, [2])), asdict(Box(Box(k))), astuple(Box("s")))
print(asdict(Counted(4)))


def names(things: list[A]) -> list[str]:
    return [f"{name}={value}" for thing in things for name, value in asdict(thing).items()]


print(names([a, a]), [astuple(x) for x in (a, a)])
print(sorted(asdict(Key("z", 1)).items(), key=lambda pair: pair[0]))
c = asdict(k)
c["name"] = 5
print(c, k, asdict(k) == {"name": "k", "number": 1}, astuple(k) == ("k", 1))
