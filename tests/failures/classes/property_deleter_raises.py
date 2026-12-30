"""An exception in the method that deletes a property."""

import sys


class Room:
    def __init__(self, guests: int) -> None:
        self._guests = guests

    def _get(self) -> int:
        return self._guests

    def _clear(self) -> None:
        if self._guests:
            raise ValueError(f"{self._guests} are still there")

    guests = property(_get, None, _clear)
    twice = property(lambda self: 2 // (self._guests - self._guests))


room = Room(len(sys.argv))
try:
    print(room.twice)
except ZeroDivisionError as problem:
    print(problem)
del room.guests
