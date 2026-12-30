"""`import` in functions, in `try` with something else for `ImportError`, and in branches."""

try:
    from typing import override
except ImportError:
    def override(f): return f

try:
    import bisect as cuts
    import heapq
except (ImportError, ModuleNotFoundError):
    cuts = None
    heapq = None

try: import string
except ImportError: string = None


class Base:
    def name(self) -> str:
        return "base"


class Inner(Base):
    @override
    def name(self) -> str:
        from string import ascii_lowercase, digits as numbers

        return ascii_lowercase[:3] + numbers[-2:]


def root(x: float) -> float:
    import math

    def twice(y: float) -> float:
        return math.sqrt(y) * 2

    return twice(x) + math.pi


def pick(kind: int) -> list[int]:
    if kind == 0:
        from itertools import accumulate as add

        return list(add([1, 2, 3]))
    elif kind == 1:
        from collections import deque

        return list(deque([4, 5], maxlen=1))
    else:
        import math as m, random

        random.seed(3)
        return [m.floor(2.5), len([random.random()])]


def size(xs: list[int]) -> int:
    from functools import reduce
    from dataclasses import dataclass
    import typing

    total: typing.Final = reduce(lambda a, b: a + b, xs, 0)
    return total


def loop() -> None:
    for i in range(2):
        import time

        print(time.time() > 0, i)


print(Inner().name(), root(4.0), pick(0), pick(1), pick(2), size([1, 2]))
print(cuts.bisect([1, 2, 3], 2), string.digits)
h = [3, 1]
heapq.heapify(h)
print(h)
loop()
if __name__ == "__main__":
    import math

    print(math.sqrt(16.0))
try:
    import os
    os.remove("/nowhere/at/all")
except OSError as e:
    print(type(e).__name__)
