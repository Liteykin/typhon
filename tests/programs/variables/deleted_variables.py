"""`del name`: the variable is gone until something sets it again."""

import sys
from collections.abc import Callable, Iterator

args = [0, *map(int, sys.argv[1:])]


class Node:
    def __init__(self, value: int, after: "Node | None") -> None:
        self.value = value
        self.after = after


def param(xs: list[int], n: int) -> int:
    total = sum(xs)
    del xs
    del n
    return total


def param_maybe(xs: list[int], text: str, drop: bool) -> str:
    if drop:
        del xs, text
    try:
        return f"{xs} {text}"
    except UnboundLocalError as error:
        return str(error)


def in_loop(n: int) -> list[str]:
    out: list[str] = []
    for i in range(n):
        if i % 2 == 0:
            name = "even" * i
        try:
            out.append(name)
            del name
        except UnboundLocalError:
            out.append("gone")
    return out


def again(xs: list[str]) -> list[str]:
    ys = xs + ["a"]
    del ys
    ys = ["b"]
    del ys
    ys = xs
    ys.append("c")
    return ys


def shared() -> Callable[[], int]:
    n = 5

    def show() -> int:
        return n

    print(show())
    del n
    try:
        show()
    except NameError as error:
        print(type(error).__name__, error)
    n = 7
    return show


def items(n: int) -> Iterator[int]:
    first = n
    yield first
    del first
    yield n
    try:
        print(first)
    except UnboundLocalError as error:
        print("in a generator:", error)
    first = 3
    yield first


def narrowed(node: Node | None) -> int:
    if node is None:
        return 0
    value = node.value
    after = node.after
    del node
    node = after
    return value + (node.value if node else 100)


def twice(flag: bool) -> str:
    x: int | str = 5
    del x
    try:
        del x
    except UnboundLocalError as error:
        return str(error)
    return ""


print(param([1, 2], 3))
print(param_maybe([1], "a", False), "|", param_maybe([1], "a", len(args) > 0))
print(in_loop(5), again(["x"]))
print(shared()())
print(list(items(4)))
print(narrowed(Node(1, None)), narrowed(Node(1, Node(2, None))), narrowed(None), twice(True))

big = [0] * 10
count = len(big)
del big
big = [1]
print(big, count)


def reads() -> int:
    return count


print(reads())
del count
try:
    print(reads())
except NameError as error:
    print(type(error).__name__, error)
try:
    del count
except NameError as error:
    print(error)
count = 3
print(reads())
for i in range(3):
    pass
del i
i = 9
print(i)
with open(__file__) as file:
    line = file.readline()
del file, line
