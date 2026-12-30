"""Tuples as results, items, keys and fields, next to values that can be `None`."""

from dataclasses import dataclass


def divide(a: int, b: int) -> tuple[int, int]:
    return a // b, a % b


def find(xs: list[int], x: int) -> int | None:
    for i, v in enumerate(xs):
        if v == x:
            return i
    return None


def mean(xs: list[float]) -> float | None:
    if not xs:
        return None
    return sum(xs, 0.0) / len(xs)


def swap(p: tuple[int, float]) -> tuple[float, int]:
    a, b = p
    return b, a


def fib(n: int) -> int:
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def big(n: int) -> tuple[int, int, int, int, int, int, int, int, float]:
    return n, n + 1, n + 2, n + 3, n + 4, n + 5, n + 6, n + 7, n / 2


@dataclass
class P:
    pos: tuple[float, float]
    tag: int | None = None


def main() -> None:
    q, r = divide(17, 5)
    print(q, r, divide(-17, 5))
    t = (1, 2.5, True)
    print(t, t[0], t[-1], t[1] * 2, len(t))
    print((1,), ((1, 2), 3.0))
    xs = [5, 3, 9]
    print(find(xs, 9), find(xs, 4))
    i = find(xs, 3)
    if i is not None:
        print(i + 1)
    m = mean([])
    print(m, mean([1.0, 2.0]))
    print(m is None, find(xs, 5) == 0)
    print(swap((1, 2.0)), fib(90))
    b = big(3)
    print(b, b[8], b == big(3), b < big(4))


def loops() -> None:
    pairs = [(3, 1.5), (1, 2.5), (2, 0.5), (1, 0.25)]
    for n, x in pairs:
        print(n, x)
    pairs.sort()
    print(pairs)
    print(sorted(pairs), min(pairs), max(pairs))
    for i, (n, x) in enumerate(pairs):
        print(i, n, x)
    for a, b in zip([1, 2, 3], [4.0, 5.0]):
        print(a, b)
    for i, (a, b2) in enumerate(zip(range(3), range(10, 0, -3)), 5):
        print(i, a, b2)
    for i in reversed(range(5)):
        print(i, end=" ")
    print()
    for i in reversed(range(1, 20, 7)):
        print(i, end=" ")
    print()
    for x2 in reversed([1, 2, 3]):
        print(x2, end=" ")
    print()
    print([a * b for a, b in zip([1, 2, 3], [4, 5, 6])])
    print([(i, i * i) for i in range(4)])
    print([i for i, v in enumerate([3, 0, 4]) if v])
    print(list(enumerate([7, 8])), list(zip([1], [2])), list(reversed([1, 2])))
    print(sum(range(10)), max(range(3, 9)), min(range(3, 9)), any([0, 1]), all([1, 0]), any(range(1)), all(range(0)))
    print((1, 2) in pairs2(), (1, 2) == (1, 2.0), (1, 2) != (2, 1), (1, 2) < (1, 3), (2, 1) >= (2, 1.0), (1,) + (2.5,))
    print(3 in (1, 2, 3), 4 not in (1, 2, 3))
    for x3 in (4, 5, 6):
        print(x3)


def pairs2() -> list[tuple[int, int]]:
    return [(0, 1), (1, 2)]


def objects() -> None:
    p = P((1.0, 2.0))
    print(p, p.pos[1], p.tag)
    p.tag = 4
    p.pos = p.pos[1], p.pos[0]
    print(p)
    xs = [1, 2, 3]
    xs[0], xs[2] = xs[2], xs[0]
    print(xs)
    a, (b, c) = 1, (2, 3)
    print(a, b, c)
    x, y3, z = xs
    print(x, y3, z)
    (a, b), c = (b, a), a
    print(a, b, c)
    t = ([1, 2], 3)
    t[0].append(5)
    print(t)
    u: tuple[int, float | None] = (1, None)
    print(u)
    u = (1, 2.0)
    print(u)
    ys: list[int | None] = [1, None, 3]
    print(ys, [y if y is not None else -1 for y in ys])
    for y in ys:
        if y is None:
            continue
        print(y + 1)
    total = 0
    for y in ys:
        total += y or 0
    print(total)


main()
loops()
objects()
