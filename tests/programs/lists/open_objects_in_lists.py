"""Empty deques, counters and dictionaries in lists, which get their type from what is put in."""

from collections import deque, defaultdict, Counter

n = 3
a: list[deque[str]] = [deque() for _ in range(n)]
a[0].append("x")
b: dict[str, deque[int]] = {name: deque() for name in ("a", "b")}
b["a"].append(1)
c: list[deque[int]] = [deque(), deque()]
c[0].append(1)
d: list[defaultdict[str, list[int]]] = [defaultdict(list) for _ in range(n)]
d[0]["a"].append(1)
e: dict[int, Counter[str]] = {}
e[1] = Counter()
e[1]["a"] += 1
f: list[Counter[str]] = []
f.append(Counter())
f[0]["b"] += 1
g: dict[int, Counter[str]] = {1: Counter()}
g[1]["b"] += 1
print(a, b, c, d, e, f, g)


def both(n: int) -> None:
    fast: deque[str]
    slow: list[deque[int]]
    fast, slow = deque(), [deque() for _ in range(n)]
    fast.append("a")
    slow[0].append(2)
    print(fast, slow)
    one: list[deque[int]]
    one = [deque() for _ in range(n)]
    one[0].append(2)
    two: deque[str]
    three: list[int]
    two, three = deque(), []
    print(one, two, three)


both(2)
