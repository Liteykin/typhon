"""Setting how deep calls can get in functions, which are deeper than the code of the module."""

import sys
from collections.abc import Callable, Iterator
from contextlib import contextmanager


def put(limit: int) -> None:
    try:
        sys.setrecursionlimit(limit)
        print(limit, "is set")
    except RecursionError as error:
        print(error)


def steps(count: int) -> int:
    return 0 if count == 0 else 1 + steps(count - 1)


def down(count: int) -> None:
    if count > 0:
        return down(count - 1)
    for limit in [1, 21, 22, 23, 24, 25, 3000, 1000]:
        put(limit)


class Deeper:
    def __init__(self, limit: int) -> None:
        self.limit = limit
        self.before = sys.getrecursionlimit()
        put(4)

    def __enter__(self) -> None:
        sys.setrecursionlimit(self.limit)

    def __exit__(self, *_: object) -> None:
        sys.setrecursionlimit(self.before)


@contextmanager
def deeper(limit: int) -> Iterator[int]:
    before = sys.getrecursionlimit()
    put(4)
    put(limit)
    try:
        yield before
    finally:
        put(5)
        sys.setrecursionlimit(before)


def numbers() -> Iterator[int]:
    put(4)
    yield 1
    put(5)


def twice(function: Callable[[int], None]) -> None:
    for limit in [3, 4]:
        function(limit)


def main() -> None:
    put(3)
    put(4)
    sys.setrecursionlimit(1000)
    with Deeper(5000):
        print(steps(3000), sys.getrecursionlimit())
    with deeper(6000) as before:
        put(3)
        print(before, steps(4000), sys.getrecursionlimit())
    print(sys.getrecursionlimit(), sum(numbers()))
    sys.setrecursionlimit(1000)
    twice(put)
    sys.setrecursionlimit(1000)
    try:
        print(steps(3000))
    except Exception as error:
        print(type(error).__name__, error)


put(1)
put(2)
put(3)
sys.setrecursionlimit(1000)
down(20)
main()
print(sys.getrecursionlimit())
