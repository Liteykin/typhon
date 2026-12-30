"""`dataclasses.fields` says what a data class holds, and `is_dataclass` whether something is one."""
from __future__ import annotations

import dataclasses
from dataclasses import KW_ONLY, MISSING, Field, dataclass, field, fields, is_dataclass
from typing import Any, ClassVar


@dataclass
class Point:
    x: int
    y: int = 2
    tags: list[str] = field(default_factory=list, metadata={"unit": "cm", "n": 3})
    made: ClassVar[int] = 0
    other: "Point | None" = field(default=None, repr=False, compare=False, doc="the other one")


@dataclass
class Solid(Point):
    z: dict[str, tuple[int, ...]] = field(default_factory=dict, kw_only=True, hash=False)
    y: int = 5


@dataclass(slots=True)
class Shape:
    name: str
    _: KW_ONLY
    width: int = -1
    size: float = field(init=False, default=2.5)
    scale: dataclasses.InitVar[int] = 1

    def __post_init__(self, scale: int) -> None:
        self.size *= scale


@dataclass
class Box[T]:
    item: T
    more: list[T] = field(default_factory=list)


@dataclass
class Numbers(Box[int]):
    n: int = 0


class Below(Point):
    pass


class Plain:
    pass


def show(one: Field[Any]) -> None:
    print(one.name, one.type, one.default is MISSING, one.default_factory is MISSING, one.init, one.repr)
    print("   ", one.hash, one.compare, dict(one.metadata), one.kw_only, one.doc)


for one in fields(Point) + fields(Solid(1, z={})) + fields(Shape):
    show(one)
print([one.name for one in fields(Below(1))], len(fields(Below)), [one.type for one in fields(Numbers(3))])
print(fields(Point)[0] is fields(Point)[0], fields(Point)[0] is fields(Solid)[0], fields(Point)[1] is fields(Solid)[1])
print(fields(Point)[0], fields(Point)[1], fields(Point)[3])
make = fields(Point)[2].default_factory
print(make() if make is not MISSING else None, MISSING, fields(Point)[1].default + 1)
print(is_dataclass(Point), is_dataclass(Point(1)), is_dataclass(Plain), is_dataclass(Plain()), is_dataclass(3))


def as_data(value: Any) -> Any:
    if is_dataclass(value) and not isinstance(value, type):
        return {one.name: as_data(getattr(value, one.name)) for one in fields(value)}
    if isinstance(value, (list, tuple)):
        return [as_data(part) for part in value]
    return value


print(as_data(Point(3, 4, ["a"], Solid(1, z={}))), as_data([Numbers(3), (1, "x")]))


def names(value: Any) -> None:
    try:
        print([one.name for one in fields(value)])
    except TypeError as error:
        print("no:", error)


for value in [3, None, "a", Below(2), Plain(), Shape("s"), [1]]:
    names(value)


def one_of(kind: type[Point] | type[Plain], value: Point | int | None) -> None:
    print(is_dataclass(kind), is_dataclass(value), len(fields(kind)) if is_dataclass(kind) else "-")


one_of(Below, 3)
one_of(Plain, Point(1))


@dataclass
class Options:
    path: str = field(default="", metadata={"help": "where"})
    count: int = field(default=1, metadata={"help": "how many", "short": "-c"})
    debug: bool = False


def parse(words: list[str]) -> Options:
    options = Options()
    known = {f"--{one.name}": one for one in fields(Options)}
    while words:
        one = known[words.pop(0)]
        if isinstance(one.default, bool):
            setattr(options, one.name, True)
        elif isinstance(one.default, int):
            setattr(options, one.name, int(words.pop(0)))
        else:
            setattr(options, one.name, words.pop(0))
    return options


print(parse(["--path", "x", "--debug", "--count", "4"]))
for one in fields(Options):
    print(f"{one.name:8}", one.metadata.get("help", "nothing"), "short" in one.metadata)
