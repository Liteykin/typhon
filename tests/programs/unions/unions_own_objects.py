"""Unions of objects, functions and lists that lose their other owners."""

from collections.abc import Callable


class Twice:
    def __init__(self, by: int) -> None:
        self.by = by

    def __call__(self, x: int) -> int:
        return self.by * x


class Box:
    def __init__(self, by: int) -> None:
        self.twice = Twice(by)
        self.names = [str(by), "x"]
        self.sizes = {"a": by}


def pick(first: bool, other: Callable[[int], int]) -> int:
    box = Box(3)
    chosen: Callable[[int], int] = box.twice if first else other
    box = Box(4)
    again = Box(5)
    return chosen(7) + again.twice.by + box.twice.by


def names(first: bool, n: int) -> str:
    box = Box(n)
    chosen: list[str] | dict[str, int] | int = n
    if first:
        chosen = box.names
    elif n > 3:
        chosen = box.sizes
    box = Box(n + 1)
    again = Box(n + 2)
    return f"{chosen} {box.names} {again.sizes}"


def items(all: list[list[str] | dict[str, int] | int]) -> str:
    chosen = all[0]
    all.clear()
    other = [["new", "ones"], ["new"]]
    if isinstance(chosen, list):
        chosen.append(other[0][0])
    return f"{chosen} {len(all)} {other}"


def swap(all: list[list[str] | dict[str, int]]) -> str:
    chosen = all[0]
    all[0] = all[1]
    all[1] = chosen
    if isinstance(chosen, dict):
        chosen["z"] = 26
    else:
        chosen.append("z")
    return str(all)


print(pick(True, lambda x: x), pick(False, lambda x: x + 1))
print(names(True, 1), names(False, 2), names(False, 9))
print(items([["a"], 2]), items([{"a": 1}]), items([4]))
print(swap([["a"], {"b": 1}]), swap([{"a": 1}, ["b"]]))


class Node:
    def __init__(self, next: "Node | list[Node] | int") -> None:
        self.next = next


ends: list[Node] = []
for i in range(3):
    node = Node(i)
    node.next = node
    pair = Node([node])
    inside = pair.next
    if isinstance(inside, list):
        inside.append(pair)
    ends.append(pair)
print(len(ends))
kept: list[str | list[int] | int] = ["a" * 3, [1, 2], 5]
moved = kept.pop()
moved = kept.pop()
kept.append(moved)
kept.insert(0, moved)
print(kept, moved)
total = 0
for each in kept:
    if isinstance(each, list):
        each.append(4)
        total += len(each)
    elif isinstance(each, str):
        total += len(each)
print(total, kept)
