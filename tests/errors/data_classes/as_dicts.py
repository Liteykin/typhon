"""`asdict` and `astuple` of what is no data class, can be `None`, or can't be a key."""

from dataclasses import asdict, astuple, dataclass, field


@dataclass
class Node:
    value: int
    children: list["Node"] = field(default_factory=list)


@dataclass
class Shape:
    name: str


@dataclass
class Circle(Shape):
    radius: float


@dataclass(frozen=True)
class Key:
    name: str


@dataclass
class Table:
    counts: dict[Key, int]


@dataclass
class Leaf:
    value: int


type Tree = Leaf | list[Tree]


@dataclass
class Forest:
    tree: Tree


class Plain:
    pass


def find(name: str) -> Key | None:
    return Key(name) if name else None


print(asdict(Node(1)))
print(astuple(Node(1)))
print(asdict(Shape("a")))
print(asdict(Table({Key("a"): 1})))
print(astuple(Table({Key("a"): 1})))
print(asdict(Forest([Leaf(1)])))
print(asdict(Plain()))
print(asdict(5))
print(asdict(Key))
print(asdict(find("a")))
print(asdict([Key("a")]))
print(asdict())
print(list(map(asdict, [Key("a")])))
both = asdict(Circle("c", 2.5))
length: float = both["radius"]
