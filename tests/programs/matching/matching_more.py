"""`match` with `__match_args__`, names behind a dot, dictionaries, and `match` as a name."""

import math
from collections.abc import Callable, Iterator


class Shape:
    name = "shape"


class Circle(Shape):
    __match_args__ = ("radius",)
    name = "circle"

    def __init__(self, radius: float) -> None:
        self.radius = radius


class Square(Shape):
    __match_args__ = ("side", "color")

    def __init__(self, side: float, color: str = "red") -> None:
        self.side = side
        self.color = color


class Node:
    def __init__(self, value: int, next: "Node | None" = None) -> None:
        self.value = value
        self.next = next


class Limits:
    LOW = 1
    HIGH = 10


def area(shape: Shape) -> float:
    match shape:
        case Circle(r):
            return math.pi * r**2
        case Square(side, "blue"):
            return -side
        case Square(side) if (double := side * 2) > 10:
            return double
        case Square(side=s):
            return s * s
        case Shape(name=n):
            print("other", n)
            return 0.0


def length(node: Node | None) -> int:
    match node:
        case None:
            return 0
        case Node(next=None):
            return 1
        case Node(next=Node(next=None, value=v)):
            return 2 * v
        case Node(value=v, next=rest):
            return length(rest) + v


def limit(n: int) -> str:
    match n:
        # a comment
        case Limits.LOW | Limits.HIGH:

            return "limit"
        case int(k) if k > 5:
            return f"int {k}"
        case int():
            return "small"


def kind(x: float, t: tuple[int, str, float]) -> str:
    match x:
        case 1.5:
            return "one and a half"
        case float() as y:
            pass
    match t:
        case (1, *_, last):
            return f"{y} {last}"
        case (n, _, z) if n > z:
            return "falls"
        case (_, "a" | "b" as letter, _):
            return letter
        case _:
            return "?"


def closures(xs: list[tuple[str, int]]) -> list[Callable[[], str]]:
    out: list[Callable[[], str]] = []
    for x in xs:
        match x:
            case ("skip", _):
                continue
            case ("stop", _):
                break
            case (name, n) if n:
                out.append(lambda name=name, n=n: name * n)
            case (name, _):
                out.append(lambda name=name: name + "0")
    else:
        out.append(lambda: "all")
    return out


def tokens(text: str) -> Iterator[tuple[str, str]]:
    word = ""
    for c in text + " ":
        match c:
            case "+" | "-" | "*":
                if word:
                    yield "word", word
                    word = ""
                yield "sign", c
            case " ":
                if word:
                    yield "word", word
                    word = ""
            case _:
                word += c


def nested(d: dict[str, list[int]]) -> int:
    match d:
        case {"xs": [a, b, *_], "ys": []}:
            return a * b
        case {"xs": [a, *more] | [_, a, *more]} if more:
            return a + sum(more)
        case {"xs": all_of}:
            return len(all_of)
    return -1


def same(x: int, y: int) -> str:
    match x:
        case x if x > 100:
            x = 5
        case y if (x := y + 1) > 50:
            return f"{x} {y}"
        case 7 as y:
            return f"seven {x} {y}"
        case _:
            y = 0
    return f"{x} {y}"


def big(n: int) -> str:
    match n * n:
        case 10000000000000000000000000000000000000000:
            return "huge"
        case m if m > 2**80:
            return str(m)
        case 4:
            return "four"
    return "none"


class Machine:
    def __init__(self) -> None:
        self.state = "idle"
        self.log: list[str] = []

    def step(self, event: str) -> None:
        match self.state, event:
            case "idle", "start":
                self.state = "running"
            case "running", ("pause" | "stop") as why:
                self.state = "idle" if why == "stop" else "paused"
            case "paused", "start" | "resume":
                self.state = "running"
            case state, other:
                self.log.append(f"{other} in {state}")


shapes: list[Shape] = [Circle(1.0), Square(2.0), Square(2.0, "blue"), Square(7.0), Shape()]
print([area(s) for s in shapes])
print(length(None), length(Node(5)), length(Node(1, Node(4))), length(Node(1, Node(2, Node(3)))))
print([limit(n) for n in [1, 10, 7, 3]])
print(
    kind(1.5, (1, "a", 2.0)),
    kind(2.5, (1, "a", 2.0)),
    kind(2.0, (3, "a", 2.0)),
    kind(2.0, (0, "b", 1.0)),
    kind(2.0, (0, "c", 1.0)),
)
print([f() for f in closures([("a", 2), ("skip", 1), ("b", 0)])], [f() for f in closures([("a", 1), ("stop", 1)])])
print(list(tokens("ab+c -d")))
print(nested({"xs": [3, 4], "ys": []}), nested({"xs": [3, 4, 5]}), nested({"xs": [3]}), nested({}))
print(same(200, 1), same(60, 1), same(7, 1), same(2, 1))
print(big(2), big(10**20), big(2**41), big(3))
m = Machine()
for e in ["start", "pause", "start", "stop", "stop", "x"]:
    m.step(e)
print(m.state, m.log)


def match(a: int) -> int:
    return a + 1


print(match(3), match (4))
values = [1, 2]
match values:
    case [a, b]:
        print(a + b)
match (values):
    case []:
        pass
    case [*_, last]: print(last)
match [len(values), 5]:
    case [2, n]:
        print(n)
match -values[0]:
    case -1:
        print("minus")
