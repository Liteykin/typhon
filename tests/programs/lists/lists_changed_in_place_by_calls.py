"""Lists, sets, dictionaries and tuples that a call changes with `*=`, `+=` and the like, and what its caller knows of them."""

import sys
from collections.abc import Iterator
from typing import Any


class Node:
    def __init__(self, name: str) -> None:
        self.name = f"{name} {len(sys.argv)}"


class Box:
    def __init__(self) -> None:
        self.numbers = [1, 2]
        self.nodes = [Node("first"), Node("second")]
        self.sets = 0

    @property
    def watched(self) -> list[int]:
        return self.numbers

    @watched.setter
    def watched(self, numbers: list[int]) -> None:
        self.sets += 1
        self.numbers = numbers


def count(end: int) -> Iterator[int]:
    yield from range(end)


# A `try` keeps each function a call.
def repeat(numbers: list[int], times: int) -> None:
    try:
        numbers *= times
    except MemoryError:
        print("too long")


def add(numbers: list[int], what: str) -> None:
    try:
        if what == "tuple":
            numbers += (3, 4)
        elif what == "range":
            numbers += range(3)
        elif what == "generator":
            numbers += count(3)
        elif what == "set":
            numbers += {5}
        elif what == "dictionary":
            numbers += {6: "six"}
        else:
            numbers += b"abc"
    except MemoryError:
        print("too long")


def lengths(numbers: list[int]) -> None:
    before = len(numbers)
    repeat(numbers, 3)
    print(before, len(numbers), numbers)
    for what in ["tuple", "range", "generator", "set", "dictionary", "bytes"]:
        before = len(numbers)
        add(numbers, what)
        print(what, before, len(numbers), numbers[-1])
    print(numbers[1])
    repeat(numbers, 0)
    print(len(numbers))
    try:
        print(numbers[1])
    except IndexError as error:
        print(error)


lengths([1, 2])


def add_letters(words: list[str]) -> None:
    try:
        words += "abc"
    except MemoryError:
        print("too long")


def letters(words: list[str]) -> None:
    before = len(words)
    add_letters(words)
    print(before, len(words), words)


letters(["one"])


def repeat_bytes(data: bytearray) -> None:
    try:
        data *= 3
    except MemoryError:
        print("too long")


def bytes_of(data: bytearray) -> None:
    before = len(data)
    repeat_bytes(data)
    print(before, len(data), data)


bytes_of(bytearray(b"ab"))

SHARED = [1, 2]


def change_elsewhere(box: Box, rows: list[list[int]], named: dict[str, list[int]]) -> None:
    global SHARED
    try:
        box.numbers *= 2
        rows[0] += (7,)
        named["a"] *= 2
        SHARED *= 3
    except MemoryError:
        print("too long")


def elsewhere(box: Box, first: list[int], second: list[int], third: list[int], fourth: list[int]) -> None:
    before = len(first), len(second), len(third), len(fourth)
    change_elsewhere(box, [second], {"a": third})
    print(before, (len(first), len(second), len(third), len(fourth)), first, second, third, fourth)


box = Box()
elsewhere(box, box.numbers, [1], [2, 3], SHARED)


def set_watched(box: Box) -> None:
    try:
        box.watched += [9]
        box.watched *= 2
    except MemoryError:
        print("too long")


def watch(box: Box) -> None:
    before = box.sets, len(box.numbers)
    set_watched(box)
    print(before, box.sets, len(box.numbers))


watch(Box())


def lose(nodes: list[Node], how: str, rows: list[list[Node]]) -> None:
    try:
        if how == "name":
            nodes *= 0
        elif how == "negative":
            nodes *= -1
        elif how == "method":
            nodes.__imul__(0)
        elif how == "item":
            rows[0] *= 0
        elif how == "anything":
            anything: Any = nodes
            anything *= 0
        else:
            for row in rows:
                row *= 0
    except MemoryError:
        print("too long")


def still_there(how: str) -> None:
    nodes = Box().nodes
    first = nodes[0]
    lose(nodes, how, [nodes])
    # These would get the memory of the first ones.
    others = [Node("third"), Node("fourth")]
    print(how, first.name, len(nodes), [other.name for other in others])


for how in ["name", "negative", "method", "item", "anything", "loop"]:
    still_there(how)


def take_out(names: set[str], ages: dict[str, int]) -> None:
    try:
        names -= ages.keys()
        ages |= {"d": 4, "e": 5}
    except MemoryError:
        print("too long")


def without(names: set[str], ages: dict[str, int]) -> None:
    before = len(names), len(ages)
    take_out(names, ages)
    print(before, len(names), len(ages), sorted(names), ages)


without({"a", "b", "c"}, {"a": 1, "b": 2})


def grow(numbers: list[int] | None, others: list[int] | str) -> None:
    try:
        if numbers is not None:
            numbers *= 2
        if not isinstance(others, str):
            others *= 2
    except MemoryError:
        print("too long")


def unions(numbers: list[int], others: list[int] | str) -> None:
    before = len(numbers), len(others)
    grow(numbers, others)
    print(before, len(numbers), len(others))


unions([1], [2, 3])
unions([1], "ab")


class Mixed:
    def __init__(self) -> None:
        self.pair: tuple[int, ...] = (1, 2)
        self.text = "a"
        self.items = [1]
        self.names = {1}


def change_each(
    mixed: Mixed, rows: list[tuple[int, ...]], more: dict[str, tuple[int, ...]], lists: list[list[int]]
) -> None:
    try:
        mixed.pair += (3,)
        mixed.text += "b"
        mixed.items += [2]
        mixed.names |= frozenset({5})
        rows[0] += (4,)
        more["a"] *= 2
        lists[0] += [7]
    except MemoryError:
        print("too long")


def show_each(
    mixed: Mixed, rows: list[tuple[int, ...]], more: dict[str, tuple[int, ...]], lists: list[list[int]]
) -> None:
    before = mixed.pair, mixed.text, rows[0], len(more["a"]), len(lists[0]), len(mixed.items), len(mixed.names)
    change_each(mixed, rows, more, lists)
    print(before, mixed.pair, mixed.text, rows[0], len(more["a"]), len(lists[0]), len(mixed.items), len(mixed.names))


show_each(Mixed(), [(1,)], {"a": (1, 2)}, [[1]])
