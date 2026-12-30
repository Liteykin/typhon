"""`namedtuple` doesn't say what types its parts have."""

import collections
from collections import namedtuple
from typing import NamedTuple

Move = namedtuple("Move", "start end")
Entry = collections.namedtuple("Entry", ["lower", "upper"], defaults=[0])


class Position(namedtuple("Position", "board score")):
    __slots__ = ()

    def turn(self) -> Position:
        return self._replace(score=-self.score)


print(Move(1, 2), Entry(1), Position("a", 1).turn())
