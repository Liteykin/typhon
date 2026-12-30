"""Type parameters, own methods and an own `__init__` in classes below tuples, bytes and the like."""

import sys


class Pair[A, B](tuple[A, B]):
    def first(self) -> A:
        return self[0]

    def swapped(self) -> "Pair[B, A]":
        return Pair((self[1], self[0]))


class Seq[T](tuple[T, ...]):
    def last(self) -> T:
        return self[-1]


class Blob(bytes):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, bytes) and len(other) == len(self)

    def __hash__(self) -> int:
        return 7

    def __add__(self, other: bytes) -> "Blob":
        return Blob(super().__add__(other))

    def __getitem__(self, index: int) -> int:
        return super().__getitem__(index) + 1


class Sub(Pair[int, str]):
    def first(self) -> int:
        return super().first() + 100


class Version(tuple[int, ...]):
    def __str__(self) -> str:
        return ".".join(str(part) for part in self)

    def __lt__(self, other: tuple[int, ...]) -> bool:
        print("less")
        return super().__lt__(other)


class Mixin:
    def hello(self) -> str:
        return "hello " + type(self).__name__


class Both(Mixin, tuple[int, int]):
    pass


class Frozen(frozenset[tuple[int, int]]):
    def shifted(self, by: int) -> "Frozen":
        return Frozen((x + by, y) for x, y in self)


n = len(sys.argv)
p = Pair((n, "x"))
print(p, p.first() + 1, p.swapped(), p.swapped().first().upper(), Pair(("q", 2.5)).first())
print(Seq([1, 2]).last(), Seq("ab").last(), Seq[float]([1.5]))
b = Blob(b"abc")
print(b == b"xyz", b"xyz" == b, b != b"x", hash(b), {b: 1}, b + b"d", type(b + b"d").__name__, b[0], b in [Blob(b"zzz")])
s = Sub((n, "y"))
print(s.first(), s, s.swapped(), isinstance(s, tuple))
v, w = Version((1, 2, 3)), Version((1, 10, 0))
print(v, repr(v), f"{v}", v < w, v == (1, 2, 3), v[0], v[1:])
print(Both((1, 2)).hello(), Both((1, 2)), len(Both((3, 4))))
f = Frozen([(n, 2), (3, 4)])
print(sorted(f.shifted(10)), (n, 2) in f, len(f))


class Shape(tuple[int, ...]):
    name: str = "shape"

    def __init__(self, items: tuple[int, ...]) -> None:
        self.size = len(self)


a = Shape((1, 2, 3))
print(a, a.size, a.name, vars(a))
a.name = "other"
print(a.name, Shape.name)


class Point(tuple[int, int]):
    def __init__(self, items: tuple[int, int]) -> None:
        self.total = sum(items)


print(Point((3, 4)).total, Point((3, 4)))


class Words(frozenset[str]):
    def __init__(self, items: list[str]) -> None:
        self.longest = max(items, key=len)


print(Words(["a", "bcd"]).longest, len(Words(["a", "a"])))


class Data(bytearray):
    def __init__(self, text: str) -> None:
        super().__init__(text.encode())
        self.text = text


d = Data("hé")
d.append(33)
print(d, d.text, len(d))


class Money(complex):
    unit = "EUR"


print(Money(1), Money.unit, Money(2, 3).real)


class Named(float):
    def __init__(self, value: str) -> None:
        self.text = value


print(Named("2.50"), Named("2.50").text, Named("1") + 1)
print(Money.unit, Blob.fromhex("4142"), type(Blob.fromhex("41")).__name__)


class Up(str):
    def __lt__(self, other: str) -> bool:
        return super().__lt__(other)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, str) and str(self).lower() == str(other).lower()

    def __hash__(self) -> int:
        return super().__hash__()


print(Up("a") < "b", Up("a") < Up("A"), Up("a") == "A", Up("a") != "B", hash(Up("a")) == hash("a"))


class Hex(int):
    @classmethod
    def from_bytes(cls, data: bytes) -> "Hex":
        return cls(len(data))


print(Hex.from_bytes(b"abc"))
