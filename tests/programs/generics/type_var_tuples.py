"""`TypeVarTuple` and `Unpack`, the older words for `*Ts`, and more places for them."""

from __future__ import annotations

import sys
from collections.abc import Callable
from typing import Generic, TypeVar, TypeVarTuple, Unpack

T = TypeVar("T")
Ts = TypeVarTuple("Ts")


class Event(Generic[Unpack[Ts]]):
    """Calls everything that waits for it with the same values."""

    def __init__(self) -> None:
        self.waiting: list[Callable[[Unpack[Ts]], None]] = []

    def connect(self, do: Callable[[Unpack[Ts]], None]) -> None:
        self.waiting.append(do)

    def emit(self, *args: Unpack[Ts]) -> None:
        for do in self.waiting:
            do(*args)


class Named(Event[str, *Ts]):
    pass


def with_name(text: str, *args: *Ts, times: int = 1, end: str) -> tuple[str, *Ts]:
    print(text * times, end=end)
    return (text, *args)


def fixed(*args: *tuple[int, str]) -> str:
    return args[1] * args[0]


def any_number(first: int, *args: *tuple[float, ...]) -> float:
    return first + sum(args, 0.0)


def nested(pair: tuple[*tuple[int, str], float]) -> float:
    return pair[0] + pair[2]


def swap(items: tuple[T, Unpack[Ts], int]) -> tuple[int, *Ts, T]:
    return (items[-1], *items[1:-1], items[0])


def moved(x: int, y: float) -> None:
    print("moved", x, y)


def maybe(x: int | None, text: str) -> str:
    return f"{x} {text}"


def call(do: Callable[[*Ts], T], *args: *Ts) -> T:
    return do(*args)


def partly(do: Callable[[int, *Ts], T], *args: *Ts) -> T:
    return do(len(args), *args)


class Counter:
    def __init__(self) -> None:
        self.count = 0

    def add(self, number: int, scale: float = 2.0) -> float:
        self.count += number
        return self.count * scale


event = Event[int, float]()
event.connect(moved)
event.connect(lambda x, y: print("also", x * 2, y))
event.emit(len(sys.argv), 2.5)
named = Named[int]()
named.connect(lambda name, n: print(name, n))
named.emit("n", 3)
print(with_name("ab", 1, None, end="\n"), with_name("x", times=3, end="!\n"))
print(fixed(2, "xy"), any_number(1, 2.5, 3.5), any_number(1), nested((1, "a", 2.5)))
print(swap(("a", 1.5, True, 4)), swap((2.5, 4)))
counter = Counter()
print(call(maybe, None, "a"), call(maybe, 3, "b"), call(counter.add, 4, 0.5), counter.count)
print(partly(maybe, "c"))
print(call(give := fixed, 2, "z"), give(1, "k"))
print(call(lambda: 5), call(Counter).count)
