"""What an enum can't do, itself or as the value of a variable."""

import random
from enum import Enum


class Color(Enum):
    RED = 1
    GREEN = 2


def show(kinds: type[Color]) -> None:
    print(random.choice(Color))
    print(random.sample(Color, 2))
    print(random.choices(Color, k=2))
    random.shuffle(Color)
    print(random.choice(kinds))
    print(kinds[0])
    print(kinds.BLUE)
    print(kinds(1, 2))
    print(kinds < kinds)
    a, b, c = kinds
    print(a, b, c)


def names(kinds: type[Enum]) -> list[str]:
    return [kind.name for kind in kinds]


show(Color)
print(names(Color))
