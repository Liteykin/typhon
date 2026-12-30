"""Enums as attributes, keys and parameters, with methods that change from one member to another."""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum, IntEnum, StrEnum, auto


class Status(StrEnum):
    ACTIVE = auto()
    GONE = "gone!"

    @staticmethod
    def default() -> Status:
        return Status.ACTIVE


class Priority(IntEnum):
    LOW = 1
    MID = 5
    HIGH = 10


class Kind(str, Enum):
    A = "a"
    B = "b"


class Op(Enum):
    ADD = "+"
    SUB = "-"
    MUL = "*"
    DIV = "/"
    POW = "**"
    MOD = "%"

    def __str__(self) -> str:
        return self.value

    def apply(self, a: float, b: float) -> float:
        match self:
            case Op.ADD:
                return a + b
            case Op.SUB:
                return a - b
            case Op.MUL:
                return a * b
            case Op.DIV:
                return a / b
            case Op.POW:
                return a**b
            case Op.MOD:
                return a % b


@dataclass(frozen=True)
class Token:
    op: Op
    text: str = ""


class Direction(Enum):
    NORTH = (0, 1)
    EAST = (1, 0)
    SOUTH = (0, -1)
    WEST = (-1, 0)

    @property
    def dx(self) -> int:
        return self.value[0]

    def turn(self) -> Direction:
        all = list(Direction)
        return all[(all.index(self) + 1) % len(all)]


print(Status.ACTIVE, repr(Status.GONE), Status.ACTIVE.value, f"{Status.GONE}!", Status("active"), Status.default())
print(Priority.HIGH, repr(Priority.HIGH), Priority.HIGH.value + 1, Priority(5))
print(Kind.A, repr(Kind.A), Kind.B.value)
for op in Op:
    print(op, repr(op), op.apply(7.0, 2.0), op.name.lower())
print(Token(Op.ADD, "x"), Token(Op.ADD) == Token(Op.ADD), {Token(Op.MUL): 1}[Token(Op.MUL)])
d = Direction.NORTH
for _ in range(5):
    print(d, d.dx, end=" ")
    d = d.turn()
print()


class Machine:
    state = Status.ACTIVE

    def __init__(self) -> None:
        self.at = Direction.EAST
        self.seen: set[Direction] = set()
        self.next: dict[Direction, Direction] = {x: x.turn() for x in Direction}
        self.last: Direction | None = None

    def step(self) -> None:
        self.seen.add(self.at)
        self.last = self.at
        self.at = self.next[self.at]


m = Machine()
for _ in range(3):
    m.step()
print(m.at, len(m.seen), m.last, m.state, Machine.state)


def describe(p: Priority) -> str:
    if p is Priority.LOW:
        return "low"
    elif p is Priority.MID:
        return "mid"
    else:
        return "high"


print([describe(p) for p in Priority], [p.value for p in reversed(list(Priority))])


def parity(d: Direction) -> int:
    if d in (Direction.NORTH, Direction.SOUTH):
        return 0
    if d is Direction.EAST:
        return 1
    if d is Direction.WEST:
        return 3


print([parity(d) for d in Direction])
table = {Op.ADD: "plus", Op.SUB: "minus"}
print(table.get(Op.ADD, "?"), table.get(Op.POW, "?"), Op.POW not in table)
print(any(op is Op.DIV for op in Op), [i for i, op in enumerate(Op) if op.value == "*"])
