"""`order`, `frozen`, `eq`, `kw_only` and what `field` takes."""

from dataclasses import KW_ONLY, dataclass, field, replace
from typing import ClassVar


@dataclass(order=True)
class Job:
    priority: int
    name: str = field(compare=False)
    tags: list[str] = field(default_factory=list, compare=False, repr=False)


@dataclass
class Box:
    width: float
    height: float
    area: float = field(init=False)
    label: str = "box"
    count: int = field(default=3, init=False, repr=False)

    def __post_init__(self) -> None:
        self.area = self.width * self.height


@dataclass(frozen=True)
class Key:
    name: str
    note: str = field(default="", compare=False)


jobs = [Job(3, "c"), Job(1, "a", ["x"]), Job(2, "b")]
print(sorted(jobs))
print(Job(1, "x") == Job(1, "y"), Job(1, "x") < Job(1, "y"), Job(1, "z") < Job(2, "a"), max(jobs))
b = Box(2.0, 3.0)
print(b, b.count, b == Box(2.0, 3.0, "box"), Box(1.0, 1.0, label="q"))
print({Key("a", "1"): 1}[Key("a", "2")], hash(Key("a", "1")) == hash(Key("a", "2")), Key("b"))
print(replace(b, width=5.0))


@dataclass
class Base:
    name: str
    size: int = field(default=1, repr=False)
    parts: list[str] = field(default_factory=list, init=False)


@dataclass
class Below(Base):
    extra: float = 0.5

    def __post_init__(self) -> None:
        self.parts.append(self.name)


@dataclass(kw_only=True)
class Options:
    verbose: bool = False
    level: int
    names: list[str] = field(default_factory=lambda: ["x"])
    made: ClassVar[int] = 0


@dataclass
class Mixed:
    a: int
    _: KW_ONLY
    b: int = 2
    c: str


@dataclass(order=True, frozen=True)
class Version:
    major: int
    minor: int = 0
    note: str = field(default="", compare=False)


class Special(Version):
    pass


print(Base("a"), Base("b", 2).size, Base("c") == Base("c"), Base("c") == Base("c", 2))
x, y = Base("a"), Base("b")
x.parts.append("1")
print(x, y, x == y)
print(Below("q", 3, extra=1.5), Below("w").size)
print(Options(level=3), Options(level=1, verbose=True, names=[]).names)
print(Mixed(1, c="z"), Mixed(b=3, a=4, c="") == Mixed(4, b=3, c=""))
v = [Version(1, 2, "x"), Version(1), Version(0, 9, "y")]
print(sorted(v), max(v), Version(1, 2) in v, len({Version(1, 2), Version(1, 2, "b"), Version(2)}))
print(Special(1, 2), Special(1, 2) == Version(1, 2), Special(1) == Special(1, 0, "n"), Version(1) >= Version(1, 0, "k"))
print(hash(v[0]) == hash((1, 2)))
match v[0]:
    case Version(1, minor):
        print("minor", minor)
match Mixed(5, b=1, c="s"):
    case Mixed(a, c=c):
        print(a, c)
