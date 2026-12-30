"""`pprint` of random values, for several widths and depths."""

import io
import pprint
import random
import sys
from dataclasses import dataclass, field
from typing import Any, NamedTuple


@dataclass
class Point:
    x: int
    y: float
    names: list[str] = field(default_factory=list)


class Pair(NamedTuple):
    a: int
    b: str


@dataclass(frozen=True)
class Shape:
    name: str
    corners: tuple[Point, ...]


class Own:
    def __repr__(self) -> str:
        return "Own " * 30


random.seed(len(sys.argv) + 6)
WORDS = ["a", "word", "somewhat longer", "it's", 'say "hi"', "line\nbreak", "ünï", "x" * 90, "", " ", "many words " * 9]


def value(depth: int) -> Any:
    kind = random.randrange(11 if depth > 0 else 6)
    if kind == 0:
        return random.randrange(-1000, 10 ** random.randrange(1, 18))
    if kind == 1:
        return random.random() * 100
    if kind == 2:
        return random.choice([None, True, False])
    if kind < 5:
        return " ".join(random.choice(WORDS) for _ in range(random.randrange(1, 5)))
    if kind == 5:
        return bytes([random.randrange(256) for _ in range(random.randrange(40))])
    size = random.randrange(5) if random.random() < 0.8 else random.randrange(30)
    if kind < 8:
        return [value(depth - 1) for _ in range(size)]
    if kind == 8:
        return tuple([value(depth - 1) for _ in range(size)])
    if kind == 9:
        return {random.choice(WORDS) + str(random.randrange(99)): value(depth - 1) for _ in range(size)}
    return {random.randrange(999): value(depth - 1) for _ in range(size)}


for _ in range(60):
    x = value(4)
    pprint.pprint(x)
    pprint.pprint(x, indent=4, width=random.choice([20, 40, 100]))
    print(pprint.pformat(x, compact=True, width=random.choice([1, 30, 60])))
    print(pprint.pformat(x, 2, 50, random.randrange(1, 4), sort_dicts=False))

points = [Point(i, i / 7, WORDS[: i % 4]) for i in range(5)]
pprint.pprint(points)
pprint.pp(Shape("triangle", tuple(points)), width=60)
pprint.pp({Pair(i, "b" * i): {i, i + 1, i * 40} for i in range(12)})
pprint.pprint({"set": set(range(60)), "empty": set[int](), "own": Own(), "more": [Own(), Own()]})
pprint.pprint({3: "c", 1.5: "b", True: "a", None: "n", "text": 1, (1, 2): 2, (0, 5): 3, b"x": 4}, width=30)
pprint.pprint([[1, 2, 3], [4, 5, 6]] * 3)
pprint.pprint(dict(zip("dcba", range(4))))
pprint.pprint(bytearray(b"abc" * 40))
printer = pprint.PrettyPrinter(indent=2, width=30, compact=True)
printer.pprint([list(range(20)), "abc"])
print(printer.pformat({"k": 1}), len(f"{pprint.pformat(points)}!"))
pprint.pprint("short")
pprint.pprint(12, sys.stdout)
for wrong in range(3):
    try:
        print(pprint.pformat(1, -1 if wrong == 0 else 1, wrong, 0 if wrong == 1 else 1))
    except ValueError as e:
        print(e)


def into_a_stream() -> None:
    to = io.StringIO()
    printer = pprint.PrettyPrinter(width=20, stream=to)
    printer.pprint({"a": [1, 2, 3], "b": ["long text here", "and more"]})
    printer.pprint(5)
    print(to.getvalue())


into_a_stream()
