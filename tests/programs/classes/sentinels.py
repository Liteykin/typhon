"""`sentinel`: an object that is its own type, for a value that is missing."""

from __future__ import annotations

import sys
from typing import Final

MISSING = sentinel("MISSING")
NOTHING: Final = sentinel("NOTHING", repr="<nothing>")
n = len(sys.argv)


def find(names: dict[str, int | None], name: str) -> int | None | MISSING:
    return names.get(name) if name in names else MISSING


def show(value: int | None | MISSING = MISSING) -> str:
    if value is MISSING:
        return "missing"
    if value is None:
        return "none"
    return f"{value + 1}"


def number(value: int | MISSING) -> int:
    return value if value is not MISSING else 0


class Box:
    def __init__(self, item: str | NOTHING = NOTHING) -> None:
        self.item = item

    def get(self) -> str:
        if self.item is NOTHING:
            raise KeyError("empty")
        return self.item.upper()


names = {"a": n, "b": None}
print(show(find(names, "a")), show(find(names, "b")), show(find(names, "c")), show())
print(MISSING, repr(NOTHING), str(MISSING), f"{NOTHING}", [MISSING], MISSING == MISSING, MISSING != MISSING)
print(number(n), number(MISSING), MISSING.__name__, type(MISSING).__name__, bool(MISSING), hash(MISSING) == hash(MISSING))
print(Box("text").get(), Box().item, find(names, "z") is MISSING, find(names, "a") == MISSING)
try:
    Box().get()
except KeyError as error:
    print("no", error)
other = [sentinel(name) for name in ("x", "y")]
print(other, other[0] is other[1], other[0] is other[0])
