"""`json` writes the members of enums that are texts or numbers."""

import json
import sys
from dataclasses import asdict, dataclass
from enum import Enum, Flag, IntEnum, IntFlag, StrEnum
from typing import Any, NamedTuple, TypedDict


class Color(StrEnum):
    RED = "red"
    BLUE = "bl\"ue"


class Size(IntEnum):
    S = 10
    M = 9
    L = 2 ** 70 if False else 11


class Big(int, Enum):
    H = 2 ** 80


class Real(float, Enum):
    H = 0.5
    I = float("inf")


class P(IntFlag):
    R = 4
    W = 2


class Plain(Enum):
    A = 1


class F(Flag):
    A = 1


class Named(str, Enum):
    @property
    def shout(self) -> str:
        return self.value.upper()


class N1(Named):
    X = "x"


class N2(Named):
    Y = "y"


class Turned(IntEnum):
    A = 1
    B = 2

    def __str__(self) -> str:
        return "turned"


class Point(NamedTuple):
    color: Color
    size: Size


@dataclass
class Car:
    color: Color
    sizes: list[Size]


class Rec(TypedDict):
    color: Color
    n: int


class MyList(list[Color]):
    pass


n = len(sys.argv)
print(json.dumps(asdict(Car(Color.RED, [Size.L]))))
print(json.dumps(Point(Color.RED, Size(9 + n))), json.dumps({Size.S: 1, Size.M: 2, Size.L: 3}, sort_keys=True))
print(json.dumps({Color.RED: 1, Color.BLUE: 2}, sort_keys=True), json.dumps({Color.RED: 1, "a": 2, "z": 3}, sort_keys=True))
print(json.dumps(Big.H), json.dumps([Big.H, None]), json.dumps({Big.H: Big.H}), json.dumps(Real.H), json.dumps({Real.H: 1}))
print(json.dumps(Real.I), json.dumps(P(6)), json.dumps(P(0)), json.dumps(P.R | 8))
named: list[Named] = [N1.X, N2.Y]
print(json.dumps(named), json.dumps(N1.X), json.dumps(Turned.A), json.dumps({Turned.B: Turned.A}))
rec: Rec = {"color": Color.RED, "n": n}
print(json.dumps(rec), json.dumps(MyList([Color.RED])))


def anything(value: Any) -> None:
    try:
        print(json.dumps(value))
    except (TypeError, ValueError) as error:
        print(type(error).__name__, error)


for value in [Color.RED, {"a": Size.S, "b": [Big.H, N2.Y]}, Plain.A, F.A, {Size.S: Color.BLUE}, {Plain.A: 1}, [Real.H, Real.I], P.R | P.W, {F.A: 1}]:
    anything(value)
try:
    print(json.dumps(float(Real.I), allow_nan=False))
except ValueError as error:
    print(error)
mixed: list[Color | Size | None | int] = [Color.RED, Size.S, None, 5]
print(json.dumps(mixed), json.dumps(tuple(mixed)), json.dumps({"x": mixed}, indent=1))
print(json.loads(json.dumps({"c": Color.RED}))["c"] == Color.RED)
