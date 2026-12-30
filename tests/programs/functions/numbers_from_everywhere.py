"""Where a number can come from: every way into a function, an attribute or a list counts."""

import copy
import json
import sys
from collections import Counter, deque
from collections.abc import Callable, Iterator
from dataclasses import dataclass, field, replace

ZERO = len(sys.argv) - 1


@dataclass
class Box:
    size: int
    name: str | None = None
    parts: list[int] = field(default_factory=list)


class Ordered:
    calls = 0

    def __init__(self, number: int) -> None:
        self.number = number
        self.asked = 0

    def __lt__(self, other: "Ordered") -> bool:
        self.asked += 1
        other.asked = -5
        return self.number < other.number

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Ordered):
            other.asked = 77
            return self.number == other.number
        return False

    def __hash__(self) -> int:
        self.asked = 1000
        return self.number


def small(n: int) -> str:
    return "small" if 0 <= n <= 10 else "large"


def first(items: list[int]) -> str:
    return small(items[0])


def is_empty(items: list[int]) -> bool:
    return len(items) == 0


def grown(n: int) -> int:
    return n if n > 100 else grown(n * 3 + 1)


def lists() -> None:
    a = [1, 2, 3]
    b = [4, 5]
    print([small(n) for n in a], is_empty(a), is_empty(b))
    b.extend(range(ZERO + 20, 23))
    a[1:2] = b
    print([small(n) for n in a], [small(n) for n in a[::-2]], [small(n) for n in (a + [500])[-2:]])
    c = [7] * (ZERO + 3)
    c.insert(1, -4)
    print([small(n) for n in c], [small(n) for n in sorted(c)], is_empty([1] * ZERO))
    d = copy.copy(c)
    d.append(99)
    e = [d, a]
    f = copy.deepcopy(e)
    f[0][0] = -1
    print(first(d), first(f[0]), first(e[0]), len(c), len(d))
    while c:
        c.pop()
    print(is_empty(c), is_empty(d))
    g = [1, 2, 3]
    del g[ZERO::2]
    print(small(10 * len(g)), len(g) < 3, len(g) == 3)
    q = deque(a, maxlen=4)
    q.append(-3)
    q.rotate(1)
    print([small(n) for n in q])


def objects() -> None:
    box = Box(3)
    boxes = [box, replace(box, size=5), copy.copy(box)]
    print([small(b.size) for b in boxes], [b.name is None for b in boxes])
    boxes[2].size -= 30
    boxes[1].name = "one"
    boxes[1].parts.append(40)
    print([small(b.size) for b in boxes], [b.name is None for b in boxes], [is_empty(b.parts) for b in boxes])
    loaded = json.loads('{"size": 1234, "parts": [1, 2, 3000]}')
    assert isinstance(loaded, dict)
    print(small(loaded["size"]), [small(n) for n in loaded["parts"]])


def dictionaries() -> None:
    counts: Counter[str] = Counter()
    for letter in "abracadabra":
        counts[letter] += 1
    print([small(n) for n in counts.values()], small(counts["z"]))
    places: dict[tuple[int, int], int] = {(1, 2): 3}
    places[ZERO - 4, 60] = 90
    for (x, y), n in places.items():
        print(small(x), small(y), small(n))
    names: dict[int, list[int]] = {}
    names.setdefault(5, []).append(11)
    names.setdefault(50, [1]).append(-1)
    print([small(k) for k in names], [small(v[-1]) for v in names.values()])
    seen = {1, 2} | {ZERO + 30}
    print(sorted(small(n) for n in seen))


def functions() -> None:
    def later(n: int) -> Callable[[], int]:
        return lambda: n

    def numbers(n: int) -> Iterator[int]:
        while n < 20:
            yield n
            n += 7
        yield -n

    print([small(f()) for f in (later(1), later(-1))], [small(n) for n in numbers(3)])
    print(small(grown(1)), small(max(map(abs, [-3, -30]))), small(int("7" * (ZERO + 2))))


def methods() -> None:
    items = [Ordered(n) for n in (5, 3, 9)]
    items.sort()
    print([small(i.asked) for i in items], [small(i.number) for i in items])
    table = {items[0]: 1}
    print([small(i.asked) for i in items], Ordered(3) in table, small(items[0].asked))
    print(items[1] == items[2], small(items[2].asked))


def beyond() -> None:
    box = Box(2)
    for _ in range(ZERO + 70):
        box.size *= 3
    kept = [box.size, 1]
    print(small(box.size), box.size, small(kept[0]), small(kept[1]), kept[0] % 10)
    box.size //= 3**68
    print(small(box.size), box.size)


lists()
objects()
dictionaries()
functions()
methods()
beyond()
