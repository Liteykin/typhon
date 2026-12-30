"""Python calls the `__init__` once for each name, right after the class."""

from collections.abc import Callable
import sys
from enum import Enum

print("start")


def helper(n: int) -> int:
    print("helper", n)
    return n * 10


class Noisy(Enum):
    _value_: tuple[int, str]
    A = helper(1), "a"
    B = 2, "b"
    C = 2, "b"

    def __init__(self, n: int, text: str) -> None:
        print("init", n, text)
        self.n = helper(n)


print("after", Noisy.A.n, Noisy.C.n)


class Unused(Enum):
    X = 1

    def __init__(self, n: int) -> None:
        print("unused", n)


class NoArgs(Enum):
    X = 1, 2
    Y = None

    def __init__(self, *args: object) -> None:
        self.count = len(args)


print(NoArgs.X.count, NoArgs.Y.count)


class Big(Enum):
    A = 1, 10
    B = 2, 20
    C = 3, 30
    D = 4, 40
    E = 5, 50
    F = 6, 60
    G = 7, 70

    def __init__(self, n: int, m: int) -> None:
        self.m = m

    def after(self) -> "Big":
        members = list(Big)
        return members[(members.index(self) + 1) % len(members)]


total = 0
for b in Big:
    b.m += len(sys.argv)
    total += b.m * b.after().m
print(total, [b.m for b in Big], max(Big, key=lambda b: b.m))


class Fn(Enum):
    A = 2

    def __init__(self, n: int) -> None:
        self.go: Callable[[int], int] = lambda x: x * n
        self.pairs = {n: str(n)}


print(Fn.A.go(4), Fn.A.pairs)
