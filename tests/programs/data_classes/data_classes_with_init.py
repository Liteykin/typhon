"""Data classes with their own `__init__`, and with fields that `__init__` doesn't take."""

from dataclasses import dataclass, field, replace


@dataclass
class Own:
    a: int
    b: str = "b"

    def __init__(self, text: str) -> None:
        self.a = len(text)
        self.extra = [text]


@dataclass(frozen=True, kw_only=True)
class Point:
    x: float
    y: float = 0.0
    name: str = field(default="p", repr=False)


@dataclass(frozen=True)
class Tagged:
    value: int
    tag: str = field(compare=False, default="t")
    size: int = field(init=False, default=4)


@dataclass
class Node:
    value: int
    next: "Node | None" = field(default=None, repr=False)
    seen: set[int] = field(default_factory=set, init=False, compare=False)

    def __post_init__(self) -> None:
        if self.value < 0:
            raise ValueError(f"bad value {self.value}")
        self.seen.add(self.value)


class Plain(Node):
    def __init__(self, value: int) -> None:
        super().__init__(value + 1)
        self.more = value


own = Own("hello")
print(own, own.extra, own == Own("world"), own == Own("x"))
p = Point(x=1.5)
points = [Point(x=float(i), y=2.0) for i in range(3)]
print(p, p.name, points, Point(x=1.0) == Point(x=1.0, name="q"), {p: 1}[Point(x=1.5)], replace(p, y=9.0))
t = Tagged(3, "k")
print(t, t.size, t == Tagged(3), hash(t) == hash((3, 4)), {t, Tagged(3), Tagged(4)} == {Tagged(4), Tagged(3, "z")})
n = Node(1, Node(2))
print(n, n.next, n.seen, n == Node(1, Node(2)), n == Node(1), n != Node(1, Node(2)))
print(Plain(4), Plain(4).seen, Plain(4) == Node(5), Plain(4) == Plain(4), Plain(3).more)
try:
    Node(-1)
except ValueError as e:
    print(e)
