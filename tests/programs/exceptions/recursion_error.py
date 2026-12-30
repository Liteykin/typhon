"""`RecursionError` with the limit of Python, in all kinds of calls."""

import sys
import traceback
from collections.abc import Callable, Iterator


def deep(n: int) -> int:
    try:
        return deep(n + 1)
    except RecursionError:
        return n


def down(n: int) -> int:
    return 0 if n == 0 else down(n - 1) + 1


def even(n: int) -> bool:
    return True if n == 0 else odd(n - 1)


def odd(n: int) -> bool:
    return False if n == 0 else even(n - 1)


def closed(n: int) -> int:
    def inner(k: int) -> int:
        return n if k == 0 else inner(k - 1)

    return inner(n)


def with_lambda(n: int) -> int:
    step: Callable[[int], int] = lambda k: with_lambda(k - 1)
    return 0 if n == 0 else step(n)


def largest(n: int) -> int:
    return 0 if n == 0 else max([n - 1], key=lambda k: largest(k))


def total(n: int) -> int:
    return 0 if n == 0 else sum(total(n - 1) for _ in range(1))


def listed(n: int) -> list[int]:
    return [] if n == 0 else [len(listed(n - 1)) for _ in range(1)]


def product(n: int) -> int:
    return 1 if n == 0 else n * product(n - 1)


def numbers(n: int) -> Iterator[int]:
    yield n
    yield from numbers(n + 1)


def most(work: Callable[[int], int]) -> int:
    """The first number for which this calls itself too often."""
    low, high = 1, 5000
    while low < high:
        middle = (low + high) // 2
        try:
            work(middle)
            low = middle + 1
        except RecursionError:
            high = middle
    return low


class Endless:
    def method(self) -> int:
        return self.method() + 1

    def __eq__(self, other: object) -> bool:
        return self == other

    def __hash__(self) -> int:
        return hash(self)

    def __repr__(self) -> str:
        return repr(self)

    def __str__(self) -> str:
        return f"{self}"

    def __len__(self) -> int:
        return len(self)

    def __contains__(self, x: int) -> bool:
        return x in self

    def __lt__(self, other: "Endless") -> bool:
        return self < other

    def __call__(self) -> int:
        return self()


def ask(name: str, one: Endless) -> None:
    if name == "method":
        one.method()
    elif name == "eq":
        print(one == one)
    elif name == "hash":
        hash(one)
    elif name == "repr":
        repr(one)
    elif name == "str":
        str(one)
    elif name == "len":
        len(one)
    elif name == "in":
        print(1 in one)
    elif name == "lt":
        print(one < one)
    elif name == "call":
        one()
    elif name == "numbers":
        for _ in numbers(0):
            pass


events: list[str] = []


def careful(n: int) -> int:
    try:
        return careful(n + 1)
    finally:
        if n > 995:
            events.append(str(n))


def lower(n: int) -> int:
    if n:
        return lower(n - 1)
    try:
        sys.setrecursionlimit(5)
    except RecursionError as error:
        print(error)
    return 0


print(deep(1), most(down), most(closed), most(with_lambda), most(largest), most(total))
print(most(lambda n: int(even(n))), most(lambda n: len(listed(n))), most(lambda n: product(n) % 1000))
for name in "method eq hash repr str len in lt call numbers".split():
    try:
        ask(name, Endless())
        print(name, "is fine")
    except RecursionError as error:
        print(name, repr(error), error.args)
try:
    careful(1)
except RuntimeError as error:
    print(type(error).__name__, isinstance(error, RecursionError), events)
    print("\n".join(line for line in traceback.format_exc().splitlines() if "File" not in line))

print(sys.getrecursionlimit())
sys.setrecursionlimit(50 + len(sys.argv))
print(deep(1), sys.getrecursionlimit())
for limit in (0, -5, 1, 2**31, 2**70):
    try:
        sys.setrecursionlimit(limit)
    except (ValueError, OverflowError, RecursionError) as error:
        print(type(error).__name__, error)
lower(20)
sys.setrecursionlimit(20000)
print(deep(1), down(15000), sys.getrecursionlimit())
