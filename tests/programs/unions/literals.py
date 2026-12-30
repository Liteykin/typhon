"""`Literal` in parameters, tests, overloads and type names."""

from enum import Enum
from dataclasses import dataclass, field
from typing import Literal, overload, TypeAlias
import typing


class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3


Mode = Literal["r", "w", "a"]
Level: TypeAlias = Literal[1, 2, 3]
type Side = Literal["left", "right"]


def word(mode: Mode) -> str:
    match mode:
        case "r":
            return "read"
        case "w":
            return "write"
        case "a":
            return "append"


def number(level: Level) -> str:
    if level == 1:
        return "low"
    elif level == 2:
        return "middle"
    elif level == 3:
        return "high"


def flip(side: Side) -> Side:
    return "left" if side == "right" else "right"


def warm(color: Literal[Color.RED, Color.GREEN]) -> bool:
    if color is Color.RED:
        return True
    elif color is Color.GREEN:
        return False


def pick(side: Side | None = None) -> int:
    if side is None:
        return 0
    if side in ("left",):
        return -1
    if side == "right":
        return 1


def sized(kind: typing.Literal["a", "b"], n: int) -> int:
    if kind == "a":
        size = n
    elif kind == "b":
        size = n * 2
    return size


def either(what: "Literal['x', 'y', None]") -> str:
    match what:
        case None:
            return "none"
        case "x" | "y":
            return what


@dataclass
class Options:
    mode: Mode = "r"
    sides: list[Side] = field(default_factory=lambda: ["left", "right"])


class Door:
    def __init__(self, side: Side) -> None:
        self.side: Side = side
        self.state: Literal["open", "closed"] = "closed"

    def toggle(self) -> None:
        self.state = "open" if self.state == "closed" else "closed"

    def text(self) -> str:
        if self.state == "open":
            return f"{self.side} open"
        elif self.state == "closed":
            return f"{self.side} closed"


@overload
def load(path: str, raw: Literal[True]) -> bytes: ...


@overload
def load(path: str, raw: Literal[False] = ...) -> str: ...


def load(path: str, raw: bool = False) -> str | bytes:
    if raw:
        return path.encode()
    return path


@overload
def parse(text: str, kind: Literal["int"]) -> int: ...


@overload
def parse(text: str, kind: Literal["float"]) -> float: ...


@overload
def parse(text: str, kind: str) -> int | float | str: ...


def parse(text: str, kind: str) -> int | float | str:
    if kind == "int":
        return int(text)
    if kind == "float":
        return float(text)
    return text + kind


MODES: tuple[Mode, ...] = ("r", "w", "a")
print([word(mode) for mode in MODES])
print(number(1), number(2), number(3))
print(flip("left"), flip(flip("left")))
print(warm(Color.RED), warm(Color.GREEN))
print(pick(), pick("left"), pick("right"))
print(sized("a", 4), sized("b", 4))
print(either("x"), either("y"), either(None))
print(Options(), Options("w", ["left"]))
door = Door("left")
print(door.text())
door.toggle()
print(door.text())
print(load("abc", True), load("abc"), load("abc", False))
print(parse("12", "int") + 1, parse("1.5", "float") * 2, parse("x", "y"), parse("5", kind="int"))
scores: dict[Side, int] = {"left": 1, "right": 2}
scores["left"] += 5
print(scores)
current: Side = "left"
for _ in range(3):
    current = flip(current)
print(current)
text = "r"
print(word("r"), text)
