"""Reasons why strict mode doesn't believe a program that works with what it is given."""

import math
import sys
from collections.abc import Callable
from typing import Any


class Node:
    def __init__(self, size: int) -> None:
        self.size = size
        self.next: Node | None = None

    def __eq__(self, other: object) -> bool:
        assert isinstance(other, Node)
        return self.size == other.size


class Limited(Exception):
    pass


words = sys.argv[1:]
row = [int(word) for word in words if word.isdigit()]
other = [len(word) for word in words]
more = [len(word) for word in words]
sizes = {word: len(word) for word in words}


def average(sizes: list[float]) -> float:
    return sum(max(size, 1.0) for size in sizes)


def three(a: int, b: int, c: int) -> int:
    return a


def called(row: list[int]) -> int:
    return three(*row)


def parts(row: list[int]) -> tuple[int, int]:
    first, second = row
    return first, second


def opened(path: str) -> str:
    try:
        with open(path) as file:
            return file.read()
    except OSError:
        return ""


def lines(path: str) -> int:
    try:
        file = open("a" + path)
        return len(file.readlines())
    except (OSError, ValueError):
        return 0


def checked(text: str) -> None:
    assert text.isalpha(), "only letters"
    if len(text) > 5:
        raise Limited(text)


def powers(x: float, n: int) -> float:
    assert 0.0 <= x <= 5.0 and -9 < n < 9
    return x**n


def shifted(n: int) -> int:
    assert -5 <= n < 9
    return (1 << n) + 2**n


def followed(node: Node) -> int:
    if node.next is not None:
        print("there")
        return node.next.size
    return 0


def picked(sizes: dict[str, int], find: Callable[[], str]) -> int:
    return sizes[find()] + sizes.pop(find())


def anything(value: Any) -> int:
    count: int = value
    return count


print(average([1.5]), anything(1), followed(Node(1)), Node(1) == Node(2))
print(opened(words[0]), lines(words[0]))
for word in words:
    checked(word)
print(called(row), parts(other), powers(1.0, len(words)), shifted(len(words)), math.lgamma(float(len(words))))
print(picked(sizes, lambda: "a"), "a b".split(words[0]), words[0].index("a"), min(more), min([len(word) for word in words]))
