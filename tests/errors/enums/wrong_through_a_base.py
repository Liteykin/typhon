"""Problems with members where only a base without members is known."""

import json
from enum import Enum, IntEnum


class Base(Enum):
    def tell(self) -> str:
        return self.name


class Color(Base):
    RED = 1


class Number(IntEnum):
    pass


class Size(Number):
    S = 1


def show(base: Base, number: Number) -> None:
    print(base < base, json.dumps(number), base + 1)
    print(base.RED, sorted([base]))
    base.name = "x"
    print(Base("x"), Base.RED)


show(Color.RED, Size.S)
