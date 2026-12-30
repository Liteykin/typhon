"""Own context managers around `return`, `break`, `continue` and exceptions."""

from collections.abc import Iterator
from contextlib import contextmanager


@contextmanager
def step(number: int) -> Iterator[int]:
    if number > 5:
        raise ValueError("too many")
    try:
        yield number
    finally:
        print("end of", number)


def add(number: int) -> int:
    with step(number) as first, step(first + 1) as second:
        return first + second
    return 0


def walk() -> None:
    for number in range(3):
        with step(number):
            if number == 1:
                break
            continue
    with step(1):
        raise KeyError("x")


print(add(1))
try:
    walk()
except KeyError as error:
    print(error)
for start in (5, 6):
    try:
        add(start)
    except ValueError as error:
        print(error)
