"""Types that contain only themselves, and values that don't fit one that does."""

from typing import Callable

type Json = dict[str, Json] | list[Json] | str | int | None
type A = A | int
type B = B
type C = list[C] | D
type D = dict[str, D] | C

x: Json = {"a": [1, 2.5]}
y: Json = [1, {2: 3}]
z: Json = ("a", 1)


def a(x: A, y: B, z: C) -> None:
    print(x, y, z)


def length(value: Json) -> int:
    return len(value)


def run(action: Callable[[], None] | int | None) -> None:
    action()


def run_number(action: int | str) -> None:
    action()


print(callable(), callable(1, 2))
