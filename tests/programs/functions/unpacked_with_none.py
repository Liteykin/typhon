"""Parameters that are `None` without an argument, for calls with an unpacked list."""

import sys
from dataclasses import dataclass
from typing import NamedTuple


def area(width: int, height: int | None = None, *, scale: float | None = None) -> str:
    return f"{width} {height} {scale}"


class Box:
    def __init__(self, name: str, size: int | None = None, lid: bool | None = None) -> None:
        self.text = f"{name} {size} {lid}"


ones = [1 for _ in sys.argv]
for sides in [ones, ones * 2]:
    print(area(*sides), area(*sides, scale=2.5))
for name in zip(["a", "b"]):
    print(Box(*name).text)


class Pair(NamedTuple):
    first: int
    second: int | None = None


@dataclass
class Row:
    width: int
    height: int | None = None


more = {"height": 3} if len(sys.argv) > 5 else {}
print(Pair(*ones), Pair(*ones * 2), Row(1, **more))
