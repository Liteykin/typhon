"""Members of an enum that can be called like a function."""

from enum import Enum


class Op(Enum):
    ADD = "+"
    SUB = "-"

    def __call__(self, x: int, y: int) -> int:
        return x + y if self is Op.ADD else x - y


print(Op.ADD(1, 2), Op["SUB"](1, 2), Op("-")(5, 1))
op = Op.SUB
print(op(4, 5), Op.ADD.__call__(1, 2))
