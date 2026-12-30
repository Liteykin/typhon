"""Functions that put numbers beyond 64 bits into a list, or give several of them."""

import sys

n = len(sys.argv) + 29


def pair(k: int) -> tuple[int, int]:
    a, b = 0, 1
    for _ in range(k):
        a, b = b, a + b
    return a, b


def triple(items: list[int], k: int) -> tuple[int, str, int]:
    items.append(k**40)
    return items[-1], "x", items[0]


def fill(items: list[int], k: int) -> None:
    items.append(k**50)


def name(items: list[int], k: int) -> str:
    items.append(k**50)
    return str(k)


def half(items: list[int], k: int) -> float:
    items.append(k**50)
    return k / 2


def ok(items: list[int], k: int) -> bool:
    items.append(k**50)
    return k > 2


def three(items: list[int], k: int) -> int:
    items.append(k**50)
    return 3


def bad(items: list[int], k: int) -> int:
    items.append(k**50)
    if k > 5:
        raise ValueError("too much")
    return 3


p, q = pair(92)
print(p, q)
x, y = pair(200)
print(x, y)
items = [5]
fill(items, 2)
print(items[-1])
fill(items, n)
print(items[-1], items[0])
items = [5]
print(name(items, n), items[-1])
items = [5]
print(half(items, n), items[-1])
items = [5]
print(ok(items, n), items[-1])
items = [5]
print(three(items, n), items[-1])
items = [5]
try:
    print(bad(items, n), items[-1])
except ValueError as e:
    print("no", e, items[-1])
items = [5]
a, b, c = triple(items, n)
print(a, b, c, len(items))
items = [5]
a, b, c = triple(items, 2)
print(a, b, c, len(items))


def rec(items: list[int], depth: int) -> int:
    if depth == 0:
        return items[0]
    items[0] = items[0] * 7
    return rec(items, depth - 1) + depth


print(rec([1], 10), rec([1], 40))


def swap(items: list[int]) -> None:
    items[0], items[1] = items[1], items[0]


two = [2**70 + n, 1]
swap(two)
print(two[0], two[1])
