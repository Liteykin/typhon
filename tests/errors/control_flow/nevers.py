"""`NoReturn` functions that return, and `assert_never` for what is still possible."""

from enum import Enum
from typing import Any, Literal, NoReturn, assert_never, cast


class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3


def fail(text: str) -> NoReturn:
    if text:
        raise ValueError(text)


def leave() -> NoReturn:
    return None


def name(color: Color) -> str:
    if color is Color.RED:
        return "r"
    assert_never(color)


def size(x: int | str | None) -> int:
    if isinstance(x, int):
        return x
    else:
        assert_never(x)


def kind(k: Literal["a", "b", "c"]) -> int:
    match k:
        case "a":
            return 1
        case _:
            assert_never(k)


class Parser:
    def error(self) -> NoReturn:
        raise ValueError("no")


class Quiet(Parser):
    def error(self) -> None:
        print("nothing")


def turned(x: int, xs: list[int], y: int | str) -> None:
    print(cast(str, x), cast(float, x), cast(list[float], xs), cast(bool | str, y), cast(Any, y))
    print(cast(Literal["a"], "b"))


print(name(Color.RED), size(1), kind("a"), turned(1, [1], 2))
