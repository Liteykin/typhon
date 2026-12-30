"""`make_dataclass` makes a data class out of a list of names and types."""
import dataclasses
from dataclasses import asdict, astuple, dataclass, field, fields, is_dataclass, make_dataclass, replace

Move = make_dataclass("Move", [("x", int), ("y", int, 3)])
Loose = make_dataclass("Loose", ["a", "b", ("c", str, "z")])
Longer = dataclasses.make_dataclass("Longer", [("z", int)], bases=(Move,), kw_only=True)
Empty = make_dataclass("Empty", [])


class Base:
    def hello(self) -> str:
        return "hello " + type(self).__name__


Point = make_dataclass(
    "Point",
    (("q", float), ("tags", list[str], field(default_factory=list))),
    bases=(Base,),
    frozen=True,
    order=True,
)
Alone = make_dataclass("Alone", [("x", int), ("y", int, 3)])


@dataclass
class Last(Longer):
    w: str = "w"


def total(move: Move) -> int:
    return move.x + move.y


print(Move(1), Move(1, 2) == Move(1, 2), Move(5).y, total(Move(3)), total(Longer(1, 1, z=1)))
print(asdict(Alone(1)), astuple(Alone(2)), replace(Alone(1), y=9))
print(Loose(1, "x"), Loose(None, [1]).c, Loose(1, 2) == Loose(1, 2))
print(Point(1.5), Point(2.0, ["a"]).hello(), Point(1.0) < Point(2.0))
print(Longer(1, z=3), Last(1, z=2), [one.name for one in fields(Last)], is_dataclass(Longer), len(fields(Move)))
print(Empty(), Empty() == Empty())
