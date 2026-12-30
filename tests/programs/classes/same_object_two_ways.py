"""One object that two names lead to: whoever writes to it is seen by the other."""

import sys
from collections.abc import Callable, Iterator


class Node:
    def __init__(self, value: int, items: list[int]) -> None:
        self.value = value
        self.items = items
        self.other: Node | None = None

    def itself(self) -> "Node":
        return self


def add(a: list[int], b: list[int]) -> int:
    total = 0
    for i in range(len(a)):
        a[i] += 1
        total += b[i]
    return total


def move(a: Node, b: Node) -> int:
    total = 0
    for _ in range(5):
        a.value += 1
        total += b.value
    return total


def pick(a: Node, b: Node, second: bool) -> Node:
    return b if second else a


def growing(a: list[int], b: list[int]) -> int:
    longest = 0
    for i in range(40):
        a.append(i)
        longest += len(b) + b[-1]
    return longest


def through(items: list[int]) -> Callable[[int], int]:
    def change(n: int) -> int:
        items[0] += n
        return len(items)

    return change


def walk(items: list[int]) -> Iterator[int]:
    for i in range(len(items)):
        yield items[i]


def main() -> None:
    n = len(sys.argv)
    one, two = [n, 2, 3], [n, 2, 3]
    print(add(one, two), add(one, one), one, two)
    a, b = Node(n, one), Node(2, two)
    print(move(a, b), move(a, a), move(a, a.itself()), move(pick(a, b, n == 1), b), a.value, b.value)
    a.other, b.other = b, a
    assert a.other.other is not None
    print(move(a, a.other.other), a.other.other.value)
    pairs = [(a, b), (b, b)]
    print([move(x, y) for x, y in pairs], a.value, b.value)
    print(add(a.items, one), one is a.items, growing(two, b.items), len(two))
    rows = [one] * 3 + [two]
    rows[0][1] = 50
    print(rows[2][1], add(rows[1], rows[2]), rows[0] is rows[1])
    change = through(two)
    before = two[0]
    print(change(5), two[0] - before, change(6), two[0] - before)
    seen = 0
    for value in walk(one):
        one[-1] = 100
        seen += value
    print(seen)
    table = {(n, "x"): one, (2, "y"): two}
    table[n, "x"][0] = -9
    print(one[0], add(table[n, "x"], one))
    texts: list[str | list[int]] = ["ab", one]
    last = texts[1]
    if isinstance(last, list):
        last.append(n)
    print(len(one), one[-1], texts[0])


main()
