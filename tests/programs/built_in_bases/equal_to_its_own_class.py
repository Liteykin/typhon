"""Numbers with an `__eq__` that only knows its own class, next to others."""

import sys


class E(int):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, E) and int(self) == int(other)

    def __hash__(self) -> int:
        return 1


class D(int):
    def __eq__(self, other: object) -> bool:
        if isinstance(other, D):
            return int(self) == int(other)
        return NotImplemented

    def __hash__(self) -> int:
        return 1


n = len(sys.argv)
xs: list[object] = [n, E(n), D(n), "a"]
print(xs.index(E(n)))
print(xs.index(D(n)))
print(xs.count(1))
