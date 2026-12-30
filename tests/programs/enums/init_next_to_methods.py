"""Attributes of members in methods, by name, in copies and in JSON."""

import copy, json, pickle, sys
from dataclasses import dataclass
from enum import Enum, IntEnum, StrEnum, unique
from typing import Callable


@dataclass
class Info:
    name: str
    size: int


class Outer:
    class Kind(Enum):
        SMALL = ("s", 1.5)
        LARGE = ("l", 2.5)

        def __init__(self, short: str, factor: float) -> None:
            self.short = short
            self.__factor = factor

        def times(self, n: float) -> float:
            return self.__factor * n

    def __init__(self, kind: "Outer.Kind") -> None:
        self.kind = kind


print(Outer(Outer.Kind.LARGE).kind.times(4.0), Outer.Kind.SMALL.short)


@unique
class Op(Enum):
    ADD = "+", 1
    MUL = "*", 2

    def __init__(self, sign: str, order: int) -> None:
        self.sign = sign
        self.order = order
        self.info = Info(sign, order)
        self.steps = [i * order for i in range(3)]

    def __lt__(self, other: "Op") -> bool:
        return self.order < other.order

    def __call__(self, a: int, b: int) -> int:
        return a + b if self is Op.ADD else a * b

    @property
    def both(self) -> str:
        return self.sign + str(self.order)

    @staticmethod
    def find(sign: str) -> "Op | None":
        return next((op for op in Op if op.sign == sign), None)


print(sorted([Op.MUL, Op.ADD]), Op.ADD(2, 3), Op.MUL(2, 3), Op.find("*"), Op.find("?"), Op.MUL.both, Op.ADD.info, Op.MUL.steps)
print(copy.copy(Op.ADD) is Op.ADD, copy.deepcopy(Op.MUL).info is Op.MUL.info, getattr(Op.ADD, "sign"), hasattr(Op.ADD, "sign"), hasattr(Op.ADD, "nope"))


class Http(IntEnum):
    OK = 200
    LOST = 404

    def __init__(self, code: int) -> None:
        self.is_error = code >= 400


print([h.is_error for h in Http], json.dumps({"code": Http.OK}), Http.LOST + 1)


class Word(StrEnum):
    A = "a"
    B = "b"

    def __init__(self, text: str) -> None:
        self.upper_text = text.upper()


print(Word.A.upper_text + Word.B, {w.upper_text: w for w in Word})
ops: dict[Op, int] = {Op.ADD: 1}
Op.ADD.order += len(sys.argv)
print(ops[Op.ADD], Op.ADD.order, Op["MUL"].order, {op.name: op.order for op in Op})


def show(x: object) -> str:
    return x.sign if isinstance(x, Op) else "no"


print(show(Op.ADD), show(3))
