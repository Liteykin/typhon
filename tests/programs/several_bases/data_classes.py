"""Data classes with several bases."""
from dataclasses import dataclass, field, replace


@dataclass
class P:
    x: int = 1
    y: int = 2


@dataclass
class Q(P):
    x: int = 5
    z: int = 3


@dataclass
class R(P):
    w: int = 4


@dataclass
class S(R, Q):
    v: int = 9


print(S(), S(1, 2, 3, 4, 5))
print(S() == S(), S(7) == S(), replace(S(), w=100))


@dataclass
class Stamped:
    made: str

    def stamp(self) -> str:
        return "at " + self.made


@dataclass
class Tagged:
    tags: list[str] = field(default_factory=list)

    def tag(self, text: str) -> None:
        self.tags.append(text)


@dataclass
class Note(Tagged, Stamped):
    text: str = ""


note = Note("today", text="hello")
note.tag("a")
note.tag("b")
print(note, note.stamp())


def tag(t: Tagged, text: str) -> int:
    t.tag(text)
    return len(t.tags)


other = Tagged()
print(tag(note, "c"), tag(other, "d"), other, note.tags)


class Json:
    def json(self) -> str:
        return "{" + str(self) + "}"


@dataclass(frozen=True)
class Point(Json):
    x: int
    y: int


@dataclass(frozen=True, order=True)
class Weighted(Point):
    weight: float


print(Weighted(1, 2, 0.5).json(), Weighted(1, 2, 0.5) < Weighted(1, 2, 0.75), len({Point(1, 2), Point(1, 2)}))
