"""The end of an object makes a number that needs more than 64 bits, and the function where that happens reads it."""

import gc
import weakref
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from typing import Any

seen: list[int] = [1]


class Late:
    def __init__(self, n: int) -> None:
        self.n = n

    def __del__(self) -> None:
        seen.append(self.n * self.n * self.n)


class Ring:
    def __init__(self, n: int) -> None:
        self.me: Ring | None = self
        self.late = Late(n)


class Plain:
    pass


@dataclass
class Holder:
    late: Late | None
    count: int = 0


class Context:
    def __init__(self, n: int) -> None:
        self.n = n

    def __enter__(self) -> Late:
        return Late(self.n)

    def __exit__(self, *args: object) -> None:
        pass


# Variables


def in_a_del(n: int) -> int:
    late = Late(n)
    del late
    return seen[-1]


def in_an_assignment(n: int) -> int:
    late: Late | None = Late(n)
    late = None
    seen[-1] += 16
    return seen[-1]


def without_a_name(n: int) -> int:
    Late(n)
    return seen[-1]


def in_an_expression(n: int) -> int:
    return Late(n).n % 7 + seen[-1]


def in_a_union(n: int) -> int:
    late: Late | int = Late(n)
    late = 5
    return seen[-1] + late


def as_anything(n: int) -> int:
    late: Any = Late(n)
    late = "a"
    return seen[-1] + len(late)


def in_a_tuple(n: int) -> int:
    pair = (Late(n), 3)
    pair = (Late(1), 4)
    return seen[-1] + pair[1]


def in_a_loop(n: int) -> int:
    total = 0
    for late in [Late(n), Late(n + 1), Late(3)]:
        total += seen[-1]
    late = Late(4)
    return total + seen[-1]


def at_the_end_of_a_call(n: int) -> int:
    in_a_del(1)
    take(Late(n))
    return seen[-1]


def take(late: Late) -> None:
    if late.n == 7:
        print("seven")


# Containers


def in_an_attribute(n: int) -> int:
    holder = Holder(Late(n), 5)
    holder.late = None
    holder.count += seen[-1]
    return holder.count


def in_an_item(n: int) -> int:
    lates = [Late(n), Late(1)]
    lates[0] = lates[1]
    return seen[-1]


def in_a_pop(n: int) -> int:
    lates, total = [Late(n), Late(n), Late(n)], 0
    for _ in range(3):
        lates.pop()
        total += seen[-1] + seen[0]
        seen[0] = total
    return total


def in_a_del_of_an_item(n: int) -> int:
    lates = [Late(n), Late(1)]
    try:
        del lates[0]
        found = seen[-1]
        del lates[5]
    except IndexError:
        return found + seen[-1]
    return 0


def in_a_clear(n: int) -> int:
    lates = [Late(n)]
    lates.clear()
    return seen[-1]


def in_a_slice(n: int) -> int:
    lates = [Late(n), Late(1)]
    lates[:1] = []
    return seen[-1]


def after_a_sort(n: int) -> int:
    lates = [Late(n), Late(1)]
    lates.sort(key=lambda late: late.n)
    late = lates.pop()
    del late
    return seen[-1]


def in_a_dictionary(n: int) -> int:
    lates = {1: Late(n), 2: Late(n + 1), 3: Late(n + 2)}
    lates[1] = Late(2)
    total = seen[-1]
    lates |= {2: Late(3)}
    total += seen[-1]
    try:
        lates.pop(3)
        lates.pop(9)
    except KeyError:
        total += seen[-1]
    return total


def in_a_set(n: int) -> int:
    lates = {Late(n)}
    lates -= set(lates)
    return seen[-1]


def deep_inside(n: int) -> int:
    lates = {"a": [(1, Late(n))]}
    lates["a"] = []
    return seen[-1]


def in_a_closure(n: int) -> int:
    functions = [reader(Late(n))]
    rest = functions[0]() % 5
    functions.clear()
    return seen[-1] + rest


def reader(late: Late) -> Callable[[], int]:
    return lambda: late.n


# Ways out of a block


def with_an_exception(n: int) -> int:
    total = 0
    for step in range(3):
        try:
            total += refuse(Late(n + step))
        except ValueError as error:
            total += seen[-1] + len(error.args)
        total += seen[-1]
    return total


def refuse(late: Late) -> int:
    if late.n != 7:
        raise ValueError(late.n)
    return 1


def with_an_exception_that_changes(n: int) -> int:
    try:
        try:
            refuse(Late(n))
        except ValueError:
            raise KeyError("x") from None
    except KeyError:
        found = seen[-1]
    return found + seen[-1]


def in_a_with(n: int) -> int:
    with Context(n) as late:
        late = Late(2)
        found = seen[-1]
    return found + late.n


def in_a_generator(n: int) -> int:
    def give() -> Iterator[int]:
        late = Late(n)
        yield late.n
        yield 2

    given = give()
    total = next(given) + next(given)
    for _ in given:
        pass
    return total + seen[-1]


def of_a_generator(n: int) -> Iterator[int]:
    late: Late | None = Late(n)
    yield 1
    late = None
    yield seen[-1]
    yield seen[-1] + 1


# Whatever else can end an object


def with_a_weak_reference(n: int) -> int:
    plain = Plain()
    weak = weakref.ref(plain, lambda _: seen.append(n * n * n))
    del plain
    return seen[-1] + (weak() is None)


def with_a_finalizer(n: int) -> int:
    plain = Plain()
    weakref.finalize(plain, lambda: seen.append(n * n * n))
    del plain
    return seen[-1]


def in_a_circle(n: int) -> int:
    Ring(n)
    gc.collect()
    return seen[-1]


def with_the_next_object(n: int) -> int:
    Ring(n)
    while n * n * n not in seen:
        [Ring(1) for _ in range(100)]
    found = sum(seen) - seen.count(1)
    # How many of the others are gone by now is different everywhere.
    gc.collect()
    seen.append(1)
    return found


# What is done with the number


def as_a_text(n: int) -> str:
    late = Late(n)
    text = f"{late.n}"
    del late
    return f"{text} {seen[-1]} {seen}"


def in_calls_of_the_library(n: int) -> tuple[int, int, bool]:
    late = Late(n)
    del late
    return sum(seen), max(seen), seen[-1] > 0 and seen[-1] % 2 == 0


def in_several_places(n: int) -> list[int]:
    late = Late(n)
    del late
    last = seen.pop()
    seen.append(last)
    seen.append(last)
    seen[0] = 5
    return seen[:]


ALL: list[Callable[[int], int]] = [
    in_a_del, in_an_assignment, without_a_name, in_an_expression, in_a_union, as_anything, in_a_tuple, in_a_loop,
    at_the_end_of_a_call, in_an_attribute, in_an_item, in_a_pop, in_a_del_of_an_item, in_a_clear, in_a_slice, after_a_sort,
    in_a_dictionary, in_a_set, deep_inside, in_a_closure, with_an_exception, with_an_exception_that_changes, in_a_with,
    in_a_generator, with_a_weak_reference, with_a_finalizer, in_a_circle, with_the_next_object,
]
for n in 2, 2**30, 2**61 + 1, -(2**40):
    for function in ALL:
        seen = [1]
        print(function.__name__, function(n), seen[-1])
    seen = [1]
    print(list(of_a_generator(n)), as_a_text(n))
    print(in_calls_of_the_library(n), in_several_places(n))
