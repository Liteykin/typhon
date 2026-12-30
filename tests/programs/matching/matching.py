"""`match` with numbers, texts, lists, tuples and data classes, and with conditions."""

from dataclasses import dataclass


@dataclass
class Point:
    x: int
    y: int


@dataclass
class Line:
    start: Point
    end: Point


def number(n: int) -> str:
    match n:
        case 0:
            return "zero"
        case 1 | 2 | 3:
            return "small"
        case -1:
            return "minus one"
        case x if x > 100:
            return f"large {x}"
        case _:
            return "other"


def parts(xs: list[int]) -> str:
    match xs:
        case []:
            return "empty"
        case [x]:
            return f"one {x}"
        case [1, y]:
            return f"one and {y}"
        case [x, y]:
            return f"two {x} {y}"
        case [first, *_, last] if first == last:
            return f"same ends {first}"
        case [first, *rest]:
            return f"first {first}, then {rest}"


def where(p: Point) -> str:
    match p:
        case Point(0, 0):
            return "origin"
        case Point(x=0, y=y):
            return f"on y at {y}"
        case Point(x, 0):
            return f"on x at {x}"
        case Point(x, y) if x == y:
            return f"diagonal {x}"
        case Point():
            return "somewhere"


def lines(line: Line) -> int:
    match line:
        case Line(Point(0, 0), end):
            return end.x + end.y
        case Line(start=Point(x=a), end=Point(x=b) as e):
            return a * b + e.y
    return -1


def command(text: str) -> str:
    match text.split():
        case ["go", ("north" | "south") as way]:
            return f"going {way}"
        case ["go", way]:
            return f"can't go {way}"
        case ["take", *things]:
            return f"taking {', '.join(things)}"
        case ["quit" | "exit"]:
            return "bye"
        case _:
            return "what?"


def pair(a: int, b: str) -> str:
    match a, b:
        case 0, _:
            return "zero " + b
        case (1, "x") | (2, "y"):
            return "special"
        case (n, "z") | (n, "w"):
            return f"end {n}"
        case (n, text):
            return text * n


def config(d: dict[str, int]) -> str:
    match d:
        case {"a": 1, "b": b}:
            return f"a is one, b is {b}"
        case {"a": a}:
            return f"a is {a}"
        case {}:
            return "nothing known"


def maybe(x: int | None, flag: bool) -> str:
    match x:
        case None:
            return "none"
        case 5:
            return "five"
        case n:
            match flag:
                case True:
                    return f"yes {n}"
                case False:
                    return f"no {n}"
    return "?"


print([number(n) for n in [0, 1, 3, -1, 50, 101]])
print([parts(xs) for xs in [[], [5], [1, 2], [2, 1], [4, 5, 4], [4, 5, 6, 7]]])
print([where(Point(x, y)) for x, y in [(0, 0), (0, 3), (3, 0), (4, 4), (4, 5)]])
print(lines(Line(Point(0, 0), Point(3, 4))), lines(Line(Point(2, 1), Point(3, 4))))
print([command(c) for c in ["go north", "go up", "take a b", "exit", "x y z", ""]])
print([pair(0, "q"), pair(1, "x"), pair(2, "y"), pair(3, "z"), pair(4, "w"), pair(2, "ab")])
print([config(d) for d in [{"a": 1, "b": 7}, {"a": 1}, {"b": 2}]])
print(maybe(None, True), maybe(5, True), maybe(6, True), maybe(7, False))
match number(1):
    case "small" as s:
        print("module", s)
match = 3
case = [match]
print(match, case)
