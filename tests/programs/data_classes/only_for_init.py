"""An `InitVar` is a parameter that only `__post_init__` gets."""
import sys
from dataclasses import InitVar, asdict, dataclass, field, fields, replace


@dataclass
class Area:
    x: int
    scale: InitVar[int]
    y: int = 0
    name: InitVar[str | None] = None

    def __post_init__(self, scale: int, name: str | None) -> None:
        self.y = self.x * scale
        if name:
            print("made", name)


@dataclass
class More(Area):
    more: InitVar[float] = 1.5
    z: list[int] = field(default_factory=list)

    def __post_init__(self, scale: int, name: str | None, more: float = 0.0) -> None:
        super().__post_init__(scale, name)
        self.z.append(int(more * 2))


@dataclass
class Scaled:
    x: int
    scale: InitVar[int]
    y: int = 0
    name: InitVar[str | None] = None

    def __post_init__(self, scale: int, name: str | None) -> None:
        self.y = self.x * scale + len(name or "")


@dataclass(frozen=True, order=True)
class Fixed:
    a: int
    b: int = field(hash=False, default=1)
    c: str = field(compare=False, default="", hash=True)
    d: InitVar[int] = 3

    def __post_init__(self, d: int) -> None:
        object.__setattr__(self, "b", d)


@dataclass
class Nothing:
    x: InitVar[int]


many = len(sys.argv) + 1
area = Area(2, many)
print(area, area == Area(2, 2, name="b"), area != Area(2, 4))
print(Area(1, 5, 7, "n"), [one.name for one in fields(Area)])
print(More(1, 2), More(1, 2, 3, "q", 2.5, [9]))
scaled = Scaled(2, 3, name="ab")
print(scaled, asdict(scaled), replace(scaled, x=5, scale=2), replace(scaled, scale=1, name="r"))
print(Fixed(1), Fixed(1, 2, "x", 5), Fixed(1) == Fixed(1, c="u"), Fixed(1, d=1) < Fixed(1, d=2))
print(hash(Fixed(1, d=2)) == hash(Fixed(1, d=9)), hash(Fixed(1)) == hash(Fixed(1, c="u")))
print(Nothing(3), Nothing(3) == Nothing(4))
