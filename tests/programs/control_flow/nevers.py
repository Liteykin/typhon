"""`NoReturn`, `Never` and `assert_never`, and what can be left out after a call that never returns."""

import sys
import typing
from enum import Enum
from typing import Literal, Never, NoReturn, assert_never, cast


class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3


class Shape:
    pass


class Circle(Shape):
    def __init__(self, r: float):
        self.r = r


class Square(Shape):
    def __init__(self, a: float):
        self.a = a


type Any2 = Circle | Square


def fail(text: str) -> NoReturn:
    raise ValueError(text)


def stop(code: int = 3) -> Never:
    print("stopping")
    sys.exit(code)


def forever(limit: int) -> NoReturn:
    n = 0
    while True:
        n += 1
        if n > limit:
            fail(f"reached {n}")


def area(shape: Any2) -> float:
    match shape:
        case Circle():
            return shape.r * 3
        case Square():
            return shape.a**2
        case _:
            assert_never(shape)


def name(color: Color) -> str:
    if color is Color.RED:
        return "r"
    elif color is Color.GREEN:
        return "g"
    elif color is Color.BLUE:
        return "b"
    else:
        assert_never(color)


def kind(k: Literal["a", "b"]) -> int:
    if k == "a":
        return 1
    if k == "b":
        return 2
    assert_never(k)


def first(xs: list[int]) -> int:
    if xs:
        return xs[0]
    fail("empty")


def other(xs: list[int]) -> int:
    if xs:
        return xs[0]
    return fail("nothing")


def pick(xs: dict[str, int], key: str) -> int:
    if key in xs:
        value = xs[key]
    else:
        fail(f"no {key}")
    return value + 1


class Parser:
    def error(self, text: str) -> NoReturn:
        raise SyntaxError(text)

    def number(self, text: str) -> int:
        if text.isdigit():
            return int(text)
        self.error(f"bad number {text}")


class Quiet(Parser):
    def error(self, text: str) -> NoReturn:
        raise KeyError(text)


def width(x: int | str | None) -> int:
    if x is None:
        return 0
    if isinstance(x, int):
        return x
    if isinstance(x, str):
        return len(x)
    typing.assert_never(x)


def unknown(x: int | str | None) -> int:
    n = cast(int, x)
    return n + 1


def as_text(x: int | str | None) -> str | None:
    return cast("str | None", x)


def radius(s: Shape) -> float:
    return cast(Circle, s).r


def maybe_circle(s: Shape | None) -> Circle | None:
    return cast(Circle | None, s)


print(area(Circle(1.0)), area(Square(2.0)), [name(c) for c in Color], kind("a"), kind("b"))
print(first([3]), other([4]), pick({"a": 1}, "a"), width(None), width(3), width("four"))
for test in [lambda: first([]), lambda: other([]), lambda: pick({}, "z")]:
    try:
        print(test())
    except ValueError as e:
        print("ValueError", e)
for parser in [Parser(), Quiet()]:
    try:
        print(parser.number("12"), parser.number("x"))
    except (SyntaxError, KeyError) as e:
        print(type(e).__name__, e)
try:
    forever(5)
except ValueError as e:
    print(e)
print(unknown(4), as_text(None), as_text("t"), radius(Circle(2.5)), maybe_circle(None) is None)
found = maybe_circle(Circle(1.5))
print(found.r if found is not None else "none")
print(cast(list[int], []), cast(float, 2.5), typing.cast(int, 7), [cast(int, v) for v in [1, 2]])
words = str("c")
try:
    print(kind(cast(Literal["a", "b"], words)))
except AssertionError as e:
    print("AssertionError", e)
stop(0)
print("not here")
