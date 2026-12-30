"""Data classes with options and several bases."""
import sys
from dataclasses import dataclass, field, asdict, astuple, replace, KW_ONLY


@dataclass
class Named:
    name: str
    tags: list[str] = field(default_factory=list)


@dataclass(kw_only=True)
class Sized:
    size: int = 3
    unit: str = "cm"


@dataclass(order=True)
class Box(Sized, Named):
    weight: float = 1.5


@dataclass
class Timed:
    at: int = 0
    _: KW_ONLY
    zone: str = "utc"


@dataclass
class Event(Timed, Named):
    level: int = 0


@dataclass(frozen=True)
class Point:
    x: int = 1
    y: int = 0


@dataclass(frozen=True)
class Colored:
    color: str = "red"
    y: int = 7


@dataclass(frozen=True)
class ColoredPoint(Point, Colored):
    z: int = 9


class Mixin:
    def total(self) -> int:
        return 5

    def __post_init__(self) -> None:
        print("post", type(self).__name__)


@dataclass
class Late(Mixin, Named):
    n: int = 0

    def total(self) -> int:
        return super().total() + self.n


n = len(sys.argv)
box = Box("b", size=n, weight=2.0)
print(box, Box("a") < box, asdict(box), astuple(box))
print(replace(box, unit="mm"))
event = Event("e", ["t"], 4, 5)
print(event, event == Event("e", ["t"], 4, 5), event.at, event.zone)
point = ColoredPoint("blue", 1, 2, 3)
print(point, hash(point) == hash(ColoredPoint("blue", 1, 2, 3)), ColoredPoint(x=n), {point: 1}[point])
late = Late("l", n=4)
print(late, late.total(), isinstance(late, Named), isinstance(late, Mixin))


def show(named: Named) -> str:
    named.tags.append("!")
    return named.name + str(named.tags)


print(show(box), show(event), show(late), show(Named("n")))
match event:
    case Event(name, tags, at):
        print(name, tags, at)
match box:
    case Named(name, tags):
        print(name, tags)
