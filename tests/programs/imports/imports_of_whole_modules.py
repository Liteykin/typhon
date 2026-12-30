"""`import typing as t` and `import dataclasses`: names in types and decorators behind a dot."""

import abc
import dataclasses
import dataclasses as dc
import enum
import typing
import typing as t


class Level(enum.IntEnum):
    LOW = 1
    HIGH = enum.auto()


class Kind(str, enum.Enum):
    A = "a"
    B = "b"


@dataclasses.dataclass(frozen=True)
class Point:
    x: int
    y: int = dataclasses.field(default=3)


@dc.dataclass
class Bag:
    items: t.List[int] = dc.field(default_factory=list)
    names: "t.Dict[str, t.Optional[int]]" = dc.field(default_factory=dict)


class Base(abc.ABC):
    @abc.abstractmethod
    def run(self) -> t.Optional[int]: ...

    @property
    @abc.abstractmethod
    def name(self) -> str: ...


class Real(Base):
    limit: t.ClassVar[int] = 3

    def run(self) -> typing.Optional[int]:
        return None

    @property
    @t.override
    def name(self) -> str:
        return "real"


Handler = t.Callable[[int], int]
T = t.TypeVar("T", bound=t.Union[int, str])
Id = t.NewType("Id", int)
Names: t.TypeAlias = t.List[str]


class Shape(t.Protocol):
    def area(self) -> float: ...


class Box(t.Generic[T]):
    def __init__(self, item: T) -> None:
        self.item = item

    def area(self) -> float:
        return 1.5


def call(f: Handler, x: int) -> int:
    return f(x)


def each(n: int) -> t.Iterator[int]:
    for i in range(n):
        yield i


def shadow(t: list[int], enum: str) -> int:
    t.append(1)
    return len(t) + len(enum.upper())


if t.TYPE_CHECKING:
    from collections.abc import Sequence

names: Names = ["x"]
print(Level.HIGH, Level.HIGH > Level.LOW, Kind.A.value, Point(1), Bag([1]), Real().run(), Real().name)
print(call(lambda x: x + 1, 2), Box(3).item, Box("s").area(), list(each(3)), Id(4), names)
print(shadow([1], "ab"), f"{Level.LOW:>3} {Kind.B.name}")
s: Shape = Box(1)
print(s.area())
for kind in Kind:
    match kind:
        case Kind.A:
            print("is a")
        case _:
            print("other")
