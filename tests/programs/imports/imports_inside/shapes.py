"""Only defines things."""
import math
from dataclasses import dataclass
from enum import Enum
from typing import NamedTuple

SIZE = 8
NAMES = ["a", "b"]
LOW = -1
SAME: dict[str, int] = {"x": 1}


@dataclass
class Point:
    x: int
    y: int = 0


class Pair(NamedTuple):
    a: int
    b: str = "b"


class Plain:
    count = 0

    def grow(self) -> int:
        from again import more

        Plain.count += 1
        return more(Plain.count)


def area(r: float, names: list[str] = NAMES) -> int:
    names.append("c")
    return math.floor(math.pi * r) + len(names)


if __name__ == "__main__":
    print(area(2.0))
