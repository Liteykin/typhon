"""`property(get, set, delete)` with methods of the class."""

import sys


class Room:
    def __init__(self, size: int) -> None:
        self._size = size
        self.log: list[str] = []

    def _get(self) -> int:
        self.log.append("get")
        return self._size

    def _set(self, value: int) -> None:
        if value < 0:
            raise ValueError(f"bad {value}")
        self._size = value

    def _del(self) -> None:
        self._size = -1

    def _name(self) -> str:
        return f"room {self._size}"

    read = _get
    size = property(read, _set, _del, "How big it is")
    name = property(_name)
    title = property(fget=_name, doc="The same")
    both = property(_get, fset=_set)
    gone = property(_get, None, _del)


class Hall(Room):
    def _get(self) -> int:
        return 1000

    def _name(self) -> str:
        return "hall"


def rooms(count: int) -> list[Room]:
    return [Room(count), Hall(count + 5)]


for r in rooms(len(sys.argv)):
    print(r.size, r.name, r.title, r.both, r.gone)
    r.size = 7
    r.size += 1
    r.both = 9
    print(r.size, r.log)
    del r.size
    print(r.size, r.name)
    del r.gone
    try:
        r.size = -5
    except ValueError as problem:
        print(problem)
    print(hasattr(r, "size"), getattr(r, "name"), vars(r))
    setattr(r, "size", 3)
    print(r.size)
