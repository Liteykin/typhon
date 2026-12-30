"""A test or a new value says that something is no longer `None`."""

from dataclasses import dataclass


class A:
    def __init__(self) -> None:
        self.n = 1


def ints(x: int | None = None) -> int:
    if x is None:
        x = 5
    return x + 1


def full(xs: list[int] | None = None) -> list[int]:
    if xs is None:
        xs = [1]
    return xs


def empty(xs: list[int] | None = None) -> list[int]:
    if xs is None:
        xs = []
    return xs


def obj(a: A | None = None) -> A:
    if a is None:
        a = A()
    return a


def other(xs: dict[str, int] | None = None) -> dict[str, int]:
    if not xs:
        xs = {}
    return xs


def oring(xs: list[int] | None = None) -> list[int]:
    xs = xs or []
    return xs


print(ints(), full(), empty(), obj().n, other(), oring())


class Box:
    def __init__(self, items: list[int] | None = None) -> None:
        self.items = items
        self.size: int | None = None

    def add(self, x: int) -> int:
        if self.items is None:
            self.items = []
        self.items.append(x)
        if self.size is None:
            self.size = 0
        self.size += 1
        return self.size


def last(xs: list[int]) -> int | None:
    best: int | None = None
    for x in xs:
        if best is None:
            best = x
        elif x > best:
            best = x
    return best


def again(xs: list[int]) -> int:
    first: int | None = None
    count = 0
    for x in xs:
        if first is None:
            first = 100
        count += first + x
        if x == 2:
            first = None
    return count


box = Box()
print(box.add(1), box.add(2), box.items, last([3, 9, 2]), last([]), again([1, 2, 3]))


@dataclass
class Pair:
    size: int | None = None
    x: float | None = None
    name: str | None = None

    def grow(self) -> None:
        if self.size is not None and self.x is not None and self.name is not None:
            self.size += 1
            self.x *= 2.5
            self.name += "!"
            self.size //= 2
            print(self.size, self.x, self.name)


pair = Pair(7, 1.0, "b")
pair.grow()
pair.grow()
Pair().grow()
print(pair)
x: int | None = None
for i in range(4):
    if x is None:
        x = i
    x += 1
    if x == 3:
        x = None
print(x)
ys: list[int | None] = [1, None]
y = ys[0]
if y is not None:
    y += 1
    print(y)


class V:
    def __init__(self, n: int) -> None:
        self.n = n

    def __add__(self, o: "V") -> "V":
        return V(self.n + o.n)


def sum_of(vs: list[V]) -> V | None:
    all: V | None = None
    for v in vs:
        if all is None:
            all = v
        else:
            all += v
    return all


s = sum_of([V(1), V(2), V(4)])
assert s is not None
s += V(10)
print(s.n)
count: int | None = 3


def next_one() -> None:
    global count
    if count is not None:
        count += 2
        count -= 1


next_one()
print(count)
text: str | None = None
for part in ["a", "b", "c"]:
    if text is None:
        text = part
    else:
        text += part
print(text)
items: list[int] | None = None
if items is None:
    items = []
items += [1, 2]
print(items)
