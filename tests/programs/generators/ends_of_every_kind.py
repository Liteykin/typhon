"""Generators that stop, return or raise at any place."""

from collections.abc import Iterator


def counted(number: int) -> Iterator[int]:
    while True:
        yield number
        number += 1
        if number > 5:
            raise ValueError("too many")


def never_starts() -> Iterator[int]:
    raise ValueError("never")
    yield 1


def empty() -> Iterator[int]:
    return
    yield 1


def cleans_up() -> Iterator[int]:
    try:
        yield 1
    finally:
        print("clean")


def goes_on() -> Iterator[int]:
    try:
        yield 1
        raise ValueError
    except ValueError:
        yield 2
        return
    yield 3


def part_of_another() -> Iterator[int]:
    for number in goes_on():
        if number == 2:
            return
        yield number
    raise KeyError


print(list(empty()), list(goes_on()), list(part_of_another()))
for number in cleans_up():
    print(number)
for numbers in (counted(4), never_starts()):
    try:
        for number in numbers:
            print(number)
    except ValueError as error:
        print(error)
print(any(number == 1 for number in goes_on()), all(number == 1 for number in goes_on()))
print(next(empty(), 5), max(part_of_another()), sorted(goes_on(), reverse=True))
print({one: other for one in goes_on() for other in part_of_another()}, [*empty()], sum(empty()))
