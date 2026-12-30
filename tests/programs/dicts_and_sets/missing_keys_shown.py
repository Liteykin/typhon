"""What a `KeyError` shows for keys of all kinds, which is the `repr` of the key."""

import enum
import sys
from dataclasses import dataclass


class Key:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"Key<{self.n}>"


class Low(Key):
    def __repr__(self) -> str:
        return f"Low<{super().__repr__()}>"


@dataclass(frozen=True)
class Point:
    x: int
    name: str = "p"


class Color(enum.Enum):
    RED = 1
    BLUE = "b"


class Name(str):
    def __repr__(self) -> str:
        return "Name:" + str(self)


n = len(sys.argv)
keys: dict[Key, int] = {Key(0): 1}
points: dict[Point, int] = {}
colors: dict[Color, int] = {Color.RED: 1}
names: dict[Name, int] = {}
sets: dict[frozenset[Key], int] = {}
pairs: dict[tuple[int, Color], int] = {}
several: dict[int | Point | None, int] = {}


def look(number: int) -> int:
    match number:
        case 0:
            return keys[Key(n)]
        case 1:
            return keys.pop(Low(n))
        case 2:
            del keys[Key(n)]
        case 3:
            keys[Low(n)] += 1
        case 4:
            return points[Point(n)]
        case 5:
            return colors[Color.BLUE]
        case 6:
            return names[Name("a")]
        case 7:
            return sets[frozenset([Key(n)])]
        case 8:
            return pairs[n, Color.RED]
        case 9:
            return several[Point(n, "it's")]
        case 10:
            return several[None]
        case 11:
            {Color.RED}.remove(Color.BLUE)
        case 12:
            {frozenset([n])}.remove(frozenset([n, n + 1]))
    return 0


for number in range(14):
    try:
        print(look(number))
    except KeyError as error:
        print(number, error, repr(error))
