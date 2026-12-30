"""Types with something for others to read, and `assert_type`."""
import typing
from dataclasses import dataclass
from typing import Annotated, AnyStr, LiteralString, assert_type, dataclass_transform, no_type_check


@dataclass(frozen=True)
class Unit:
    name: str


Metres = Annotated[float, Unit("m"), {"min": 0, "max": [1, 2]}]
type Names[T] = Annotated[list[T], "in order"]


@dataclass
class Road:
    length: Metres
    lanes: Annotated[int, "both ways"] = 2
    names: Annotated[list[str] | None, len, lambda names: names is not None] = None


def twice(length: Metres, times: typing.Annotated[int, "how often"] = 2) -> Metres:
    return length * times


def join(first: AnyStr, second: AnyStr) -> AnyStr:
    return first + second


def query(table: LiteralString, names: Names[str]) -> str:
    return "select " + ", ".join(names) + " from " + table


def largest(values: list[AnyStr]) -> AnyStr:
    best = values[0]
    for value in values:
        if value > best:
            best = value
    return best


@dataclass_transform()
def plain(number: int) -> int:
    return number + 1


@no_type_check
def quiet(number: int) -> int:
    return number + 2


def main() -> None:
    road = Road(3.5, names=["A1"])
    print(road, twice(road.length), twice(1.0, times=3))
    print(join("a", "b"), join(b"a", b"b"), largest(["x", "z", "y"]), largest([b"p", b"q"]))
    print(query("roads", ["name", "length"]))
    total = assert_type(road.lanes + 1, int)
    names = assert_type(road.names, list[str] | None)
    print(total, names, plain(1), quiet(1))
    local: Annotated[int, "here"] = 4
    print(typing.assert_type(local, int))


main()
