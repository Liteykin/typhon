"""Patterns that can't fit the type of the value, and functions that miss a case."""

from dataclasses import dataclass


@dataclass
class Point:
    x: int
    y: int


def one(n: int) -> str:
    match n:
        case 1:
            return "one"
        case "two":
            return "two"


def two(p: Point | None) -> int:
    match p:
        case Point(x, y):
            return x + y
        case other:
            return other.x


def three(text: str) -> int:
    match text:
        case [a, b]:
            return 2
        case {"a": 1}:
            return 3
    return 0


def four(p: Point) -> int:
    match p:
        case Point(z=1):
            return 1
        case Point(x=a) if a > 3:
            pass
    return a


def five(t: tuple[int, int]) -> int:
    match t:
        case (a, b, c):
            return a
        case (a, b):
            return b


def six(flag: bool, xs: list[int]) -> int:
    match flag:
        case True:
            match xs:
                case [x, *_]:
                    return x
                case [x, y]:
                    return y
        case False:
            return 2
