"""`__getattr__` in a generic class, and one that sets what it is asked for."""

import sys
from typing import Any


class Vector[T]:
    def __init__(self, first: T, second: T) -> None:
        self.first = first
        self.second = second

    def __getattr__(self, name: str) -> list[T]:
        names = {"f": self.first, "s": self.second}
        try:
            return [names[letter] for letter in name]
        except KeyError:
            raise AttributeError(f"no {name}") from None


v = Vector(1, 2)
print(v.fs, v.sf, v.ffff)
w = Vector("a", "b")
print(w.fs + w.s)
try:
    print(v.xyz)
except AttributeError as error:
    print(error)


class Lazy:
    def __getattr__(self, name: str) -> Any:
        if name == "heavy":
            print("computing")
            self.heavy = 42
            return self.heavy
        raise AttributeError(f"{type(self).__name__!r} object has no attribute {name!r}")


z = Lazy()
print(z.heavy, z.heavy)
print(hasattr(z, "light"))
try:
    z.light
except AttributeError as error:
    print(error)
