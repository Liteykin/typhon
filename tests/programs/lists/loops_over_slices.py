"""Loops over a part of a list. A slice is a list of its own, whatever happens to the first one."""

import random
import sys
from collections.abc import Iterator
from dataclasses import dataclass

ONE = len(sys.argv)
FAR = 10**30 * ONE


@dataclass
class Box:
    name: str


class Shelf:
    def __init__(self, count: int) -> None:
        self.boxes = [Box(f"b{i}") for i in range(count)]

    def empty(self) -> None:
        self.boxes = []

    def swap(self) -> None:
        self.boxes[0], self.boxes[-1] = self.boxes[-1], self.boxes[0]


def every_bound(numbers: list[int]) -> None:
    bounds: list[int | None] = [None, -FAR, -9, -4, -3, -1, 0, 1, 2, 3, 4, 9, FAR]
    seen = 0
    for start in bounds:
        for stop in bounds:
            forward = [n for n in numbers[start:stop]]
            back = [n for n in reversed(numbers[start:stop])]
            counted = [(i, n) for i, n in enumerate(numbers[start:stop], 5)]
            part = numbers[start:stop]
            assert forward == part and back == part[::-1] and counted == list(enumerate(part, 5))
            for n in numbers[start:stop]:
                seen = seen * 3 % 1_000_003 + n
    print(seen)


def changed_in_the_loop(numbers: list[int]) -> None:
    for n in numbers[1:]:
        numbers.append(n * 10)
    print(numbers)
    for i, n in enumerate(numbers[:3]):
        numbers[i + 1] = n + 100
    print(numbers)
    for n in reversed(numbers[-3:]):
        numbers[-2] += n
    print(numbers)
    for n in numbers[2:5]:
        numbers.sort()
        print(n, end=" ")
    for n in numbers[2:5]:
        numbers.reverse()
        print(n, end=" ")
    for n in numbers[2:5]:
        random.shuffle(numbers)
        print(n in numbers, end=" ")
    for _ in numbers[ONE:]:
        del numbers[0]
    print(len(numbers))


def replace(numbers: list[int], at: int) -> int:
    numbers[at] = -1
    return at


def changed_by_others() -> None:
    numbers = [1, 2, 3, 4]
    same = numbers
    for n in numbers[1:]:
        same[2] = 9
        print(n, end=" ")
    for n in numbers[1:]:
        replace(same, 3)
        print(n, end=" ")
    print([replace(numbers, 2) + n for n in numbers[1:]], [n for n in numbers[replace(numbers, 1) :]])
    for a, b in zip(numbers[1:], [replace(numbers, i) for i in range(4)]):
        print(a, b, end=" ")
    for n in numbers[: numbers.pop()]:
        print(n, end=" ")
    print(numbers)
    rows = [[1], [2], [3]]
    for row in rows[1:]:
        rows[2] += [ONE]
        rows[0] = row
        row.append(5)
    print(rows)


def objects() -> None:
    shelf = Shelf(4)
    for box in shelf.boxes[1:]:
        shelf.empty()
        print(box.name, end=" ")
    shelf = Shelf(4)
    for box in shelf.boxes[1:]:
        shelf.swap()
        print(box.name, end=" ")
    shelf = Shelf(3)
    for box in shelf.boxes[:2]:
        box.name += "x"
        shelf = Shelf(1)
    print(box.name, shelf.boxes)
    words = ["a", "b", "c"]
    for word in words[1:]:
        words = [word + "!"]
        print(word, words, end=" ")
    print(sorted(word + words[0] for word in words[0:]))


def later_ones(numbers: list[int]) -> Iterator[int]:
    for n in numbers[1:]:
        yield n


kept = [Box("one"), Box("two"), Box("three")]


def forget() -> None:
    global kept
    kept = []


def interrupted() -> None:
    numbers = [1, 2, 3, 4]
    for n in later_ones(numbers):
        numbers[-1] = 50
        print(n, end=" ")
    for n in later_ones(numbers):
        numbers.insert(0, n)
        print(n, end=" ")
    for a, b in zip(later_ones(numbers), numbers[1:]):
        numbers[2] = 70
        print(a, b, end=" ")
    for box in kept[1:]:
        forget()
        print(box.name, end=" ")
    try:
        for n in numbers[1:]:
            if n > 2:
                raise ValueError(n)
    except ValueError as error:
        numbers[1] = 8
        print(error, numbers[1:3])
    functions = [lambda: numbers.reverse(), lambda: None]
    for n in numbers[2:]:
        functions[0]()
        print(n, end=" ")
    print()


def tested() -> None:
    numbers = [5, 6, 7, 8]
    print([n for n in numbers[1:] if n % 2 == 0], sum(n for n in numbers[:-1] if n > 5), any(n > 7 for n in numbers[-2:]))
    print([n for n in numbers[1:] if replace(numbers, 3) and n], [n * m for n in numbers[1:] for m in numbers[:2] if m > n])
    print([n + replace(numbers, m) for n in numbers[1:] for m in range(4)], numbers)
    print(max(n for n in numbers[1:]), "".join([str(n) for n in numbers[:3]]), {n: m for n, m in enumerate(numbers[2:])})
    for a, b in zip((n for n in numbers[1:]), [replace(numbers, i) for i in range(1, 4)]):
        print(a, b, end=" ")
    print([x for x in [n for n in numbers[1:]][1:] if x], [row[1:] for row in [numbers, numbers][1:]])


def pairs(values: list[float]) -> None:
    print([b - a for a, b in zip(values, values[1:])], sum(b * a for a, b in zip(values[:-1], values[1:])))
    for a, b, c in zip(values, values[1:], values[2:]):
        print(a + b + c, end=" ")
    maybe: list[float] | None = values if ONE else None
    for value in maybe[-2:] if maybe else []:
        print(value, end=" ")
    print([value for value in (values if ONE else [])[1:][1:]], [v for v in [1.5, 2.5, 3.5][ONE:]])


for size in (0, 1, 3, 5):
    every_bound(list(range(size)))
changed_in_the_loop([1, 2, 3])
changed_by_others()
objects()
interrupted()
tested()
pairs([1.0, 2.5, 4.0, 8.0])
