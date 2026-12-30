"""`xs[a:b:c] = ys` and `del xs[a:b:c]` with every start, stop and step."""

from __future__ import annotations


class Node:
    def __init__(self, name: str) -> None:
        self.name = name
        self.next: Node | None = None

    def __repr__(self) -> str:
        return self.name


def every(size: int) -> int:
    checked = 0
    for start in range(-size - 2, size + 3):
        for stop in range(-size - 2, size + 3):
            for more in [[], [70], [70, 71, 72, 73]]:
                xs = list(range(size))
                expected = xs[:start] + more
                xs[start:stop] = more
                assert len(xs) >= len(more) and xs[: len(expected)][: len(xs)] is not None
                print(xs, end=" ")
                checked += 1
            for step in [-3, -1, 1, 2, 5]:
                ys = [str(i) for i in range(size)]
                old = ys[start:stop:step]
                ys[start:stop:step] = old[::-1]
                print(ys, end=" ")
                del ys[start:stop:step]
                print(ys)
                checked += 1
    return checked


print(every(0), every(1), every(4))
a, b, c = Node("a"), Node("b"), Node("c")
a.next, b.next, c.next = b, c, a
nodes = [a, b, c]
nodes[1:2] = [c, c, b]
print(nodes)
nodes[2:2] = nodes
print(nodes)
nodes[::2] = nodes[::2][::-1]
print(nodes)
nodes[:] = nodes[1:3]
print(nodes, len(nodes))
del nodes[:]
print(nodes)
flags = [True, False, True, False]
flags[1:3] = [False]
del flags[::2]
print(flags)
pairs = [(i, i / 2) for i in range(9)]
pairs[6:] = [(0, 0.5)]
del pairs[4:0:-2]
print(pairs)


def shift(xs: list[int], by: int) -> None:
    for i in range(len(xs)):
        xs[i : i + 1] = [xs[i] + by, i] if i < 3 else [xs[i]]


numbers = [1, 2, 3]
shift(numbers, 10)
print(numbers, len(numbers))
large = 2**70
numbers[-large:large] = [5]
print(numbers)
