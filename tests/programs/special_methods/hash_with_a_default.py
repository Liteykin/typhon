"""A `__hash__` with one more parameter gets its default wherever something looks for a key."""

import sys


class Salted:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Salted) and self.n == other.n

    def __hash__(self, salt: int = 7, *, more: int = 1) -> int:
        return self.n * salt + more


one = len(sys.argv)
print(hash(Salted(one)), Salted(one).__hash__(), Salted(one).__hash__(3), Salted(one).__hash__(3, more=2))
print(len({Salted(one), Salted(1), Salted(2)}), {Salted(one): "a"}[Salted(1)], Salted(2) in {Salted(one): "a"})
some: set[Salted | int | None] = {Salted(one), 8, None}
print(Salted(1) in some, 8 in some, None in some, len(some | {Salted(1), Salted(3)}))
