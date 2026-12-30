"""Texts that aren't in a `Literal`, and tests that miss one of its values."""

from enum import Enum
from typing import Literal, overload

Mode = Literal["read", "write"]


class Color(Enum):
    RED = 1
    GREEN = 2


def opened(mode: Mode, level: Literal[1, 2] = 1) -> str:
    if mode == "read":
        return "r"
    elif mode == "write":
        return "w"


def half(mode: Mode) -> str:
    if mode == "read":
        return "r"


def three(mode: Literal["a", "b", "c"]) -> str:
    return opened(mode)


def left(mode: Literal["read", "write", "other"]) -> str:
    if mode == "other":
        return ""
    return opened(mode)


def bad() -> Mode:
    return "raed"


class Box:
    def __init__(self) -> None:
        self.mode: Mode = "red"


@overload
def load(raw: Literal[True]) -> bytes: ...


@overload
def load(raw: Literal[False]) -> str: ...


def load(raw: bool) -> str | bytes:
    return b"" if raw else ""


def warm(color: Literal[Color.RED]) -> int:
    return 1


opened("raed")
opened('wriet')
opened("read", 3)
opened(mode="x", level=2)
opened("read" if len("ab") == 2 else "rite")
modes: list[Mode] = ["read", "weird"]
table: dict[Mode, int] = {"read": 1, "wirte": 2}
kind: Literal["a", "b"] | None = None
kind = "c"
flag = len(modes) > 1
print(load(flag))
warm(Color.GREEN)
x: Literal[1.5] = 1.5
