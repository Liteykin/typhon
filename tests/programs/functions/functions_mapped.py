"""`map` and `filter`, taken apart, in lists, and going over several lists at once."""

from math import sqrt
from dataclasses import dataclass


@dataclass
class P:
    x: int
    y: int

    def total(self) -> int:
        return self.x + self.y


def add(a: int, b: int) -> int:
    return a + b


def is_even(n: int) -> bool:
    return n % 2 == 0


line = "3 4"
a, b = map(int, line.split())
print(a, b)
first, *rest = map(int, "1 2 3".split())
print(first, rest)
x, y = (int(v) for v in line.split())
print(x + y)
xs = [5, 2, 8, 1]
print(list(map(str, xs)), list(map(lambda n: n * n, xs)), sum(map(int, ["1", "2"])))
print(list(map(add, xs, [10, 20, 30])), list(map(lambda p, q: p * q, xs, xs)))
print(list(filter(is_even, xs)), list(filter(lambda n: n > 2, xs)), list(filter(None, [0, 1, 2, 0])))
print(",".join(map(str, xs)), max(map(abs, [-3, 2])), set(map(len, ["a", "bb", "c"])))
print(list(map(P.total, map(P, [1, 2], [3, 4]))), list(map(str.upper, ["a", "b"])), list(map(sqrt, [4.0, 9.0])))
print(*map(str, xs), sep="-")
print(
    sorted(map(lambda n: -n, xs)), dict(zip("ab", list(map(int, "12")))), any(map(is_even, xs)), all(map(is_even, xs))
)
table = {"a": 1, "b": 2}
print(list(map(table.get, ["a", "c"])))
for i, s in enumerate(map(str, xs)):
    print(i, s, end=" ")
print()
for word in filter(str.isalpha, ["a", "1", "b2", "c"]):
    print(word)
names: list[str | None] = ["a", None, "b"]
print([n.upper() for n in filter(None, names)])
k = 3
print(list(map(lambda n: n + k, xs)), [list(map(lambda m: m * n, [1, 2])) for n in xs])
grid = [list(map(int, row.split())) for row in ["1 2", "3 4"]]
print(grid)
print(sorted(xs, key=lambda n: -n), list(map(lambda n: (n, str(n)), xs)))
try:
    p, q = map(int, "1 2 3".split())
except ValueError as e:
    print(e)
try:
    p, q = map(int, "1".split())
except ValueError as e:
    print(e)
try:
    p, q = map(int, "1 2 3 x".split())
except ValueError as e:
    print(e)
try:
    p, *more = map(int, "".split())
except ValueError as e:
    print(e)


def later(items: list[int]) -> list[int]:
    return list(map(lambda v: 10 // v, items))


print(later([1, 2]))
