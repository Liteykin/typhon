"""Every way to sort: by numbers of all sizes, texts, tuples of both, and keys that only have an
order of their own. Equal keys must stay in their order, also with `reverse=True`.
"""

from collections.abc import Callable
from dataclasses import dataclass


class Item:
    def __init__(self, name: str, a: int, b: float, c: bool) -> None:
        self.name = name
        self.a = a
        self.b = b
        self.c = c


@dataclass(order=True, frozen=True)
class Pair:
    a: int
    b: str


class Version:
    def __init__(self, text: str) -> None:
        self.text = text

    def __lt__(self, other: "Version") -> bool:
        return self.text.split(".")[1] < other.text.split(".")[1]


def random(count: int, limit: int) -> list[int]:
    state, out = 42, [0] * count
    for i in range(count):
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648
        out[i] = state // 8 % limit
    return out


def show(items: list[Item]) -> None:
    print(" ".join(f"{i.name}/{i.a}/{i.b}/{int(i.c)}" for i in items))


def both(items: list[Item], key: Callable[[Item], tuple[str, int]]) -> None:
    show(sorted(items, key=key))
    show(sorted(items, key=key, reverse=True))


# Numbers alone.
large = 9_223_372_036_854_775_807
xs = [5, -3, large, 0, -large - 1, 7, -3, 5, large - 1]
print(sorted(xs), sorted(xs, reverse=True))
print(sorted(xs, key=lambda x: -(x // 2)), sorted(xs, key=lambda x: x % 3, reverse=True))
print(sorted([True, False, True, False, False]), sorted([True, False, True], reverse=True))
floats = [0.5, -0.0, 0.0, -1e300, 1e-320, -1e-320, 1e300, 0.0, -0.0, -0.5]
print(sorted(floats), sorted(floats, reverse=True))
print(sorted(floats, key=lambda x: x * 2), sorted(floats, key=lambda x: -x))
print(sorted([float("inf"), 1.0, float("-inf")]), sorted([-0.0, 0.0]), sorted([0.0, -0.0], reverse=True))
short: list[float] = [float("nan")]
print(sorted(short), sorted([3]), sorted([3], key=lambda x: "a", reverse=True))
for size in [0, 1, 2, 3, 19, 20, 21, 50, 1000]:
    numbers = random(size, 1000)
    places = sorted(range(size), key=lambda i: numbers[i] % 10)
    good = all(
        (numbers[a] % 10, a) < (numbers[b] % 10, b) for a, b in zip(places, places[1:])
    )
    back = sorted(range(size), key=lambda i: numbers[i] % 10, reverse=True)
    fine = all(
        (-(numbers[a] % 10), a) < (-(numbers[b] % 10), b) for a, b in zip(back, back[1:])
    )
    down = sorted(numbers, reverse=True)
    print(size, good, fine, down == sorted(numbers)[::-1], sum(down) == sum(numbers))

# Texts, with the same start, with zeros in them, and longer than one register.
words = [
    "shared-b", "shared-", "shared-a\0", "shared-a", "shared-a\0b", "shared-ä", "shared-longer than", "shared-longer"
]
print(sorted(words))
print(sorted(words, reverse=True))
print(sorted(["", "b", "", "a", "\0", "\0\0"]), sorted(["abcdefgh", "abcdefghi", "abcdefg"], key=lambda t: t))
print(sorted(["Bob", "alice", "Carol", "bob"], key=lambda t: t.lower()))
print(sorted(["x"] * 3 + ["w"]), sorted(["x", "x"], key=lambda t: t, reverse=True))

# Tuples of both.
items = [
    Item(f"{'ab'[n % 2]}{n % 7}", n % 5 - 2, (n % 3 - 1) / 4, n % 4 == 0) for n in random(24, 1000)
]
both(items, lambda i: (i.name, i.a))
both(items, lambda i: (i.name[0], -i.a))
both(items, lambda i: ("same", i.a * 4_000_000_000_000_000_000))
show(sorted(items, key=lambda i: (i.c, i.b, i.name)))
show(sorted(items, key=lambda i: (i.c, i.b, i.name), reverse=True))
show(sorted(items, key=lambda i: (i.b, i.a * large // 3, i.c)))
show(sorted(items, key=lambda i: (i.b, i.a * large // 3, i.c), reverse=True))
show(sorted(items, key=lambda i: ((i.a, i.c), (i.b, i.name))))
show(sorted(items, key=lambda i: ((i.a, i.name * 4), i.b), reverse=True))
pairs = [(n % 4, str(n)) for n in random(12, 500)]
pairs.sort(key=lambda p: p[0])
print(pairs, sorted(pairs), sorted(pairs, reverse=True))
pairs.sort(reverse=True)
print(pairs, max(pairs), min(pairs, key=lambda p: p[1]))

# Keys without such numbers.
print(sorted([Pair(3, "a"), Pair(2, "b"), Pair(2, "a"), Pair(3, "a")]))
print(sorted([4, 2, 9, 7], key=lambda n: Pair(n % 2, str(n)), reverse=True))
print([v.text for v in sorted([Version("1.10"), Version("1.9"), Version("1.10.0"), Version("1.9")])])
print([v.text for v in sorted([Version("1.10"), Version("1.9"), Version("1.10.0")], reverse=True)])

# NaN only matters where something is compared with it.
nan = float("nan")
print([n for n, _ in sorted([(2, 1.0), (1, 0.5), (3, 2.0)], key=lambda p: (p[0], nan if p[0] == 9 else p[1]))])
