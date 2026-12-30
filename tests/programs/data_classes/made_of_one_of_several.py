"""`asdict` and `astuple` of attributes that are one of several things with data classes in them."""

from dataclasses import asdict, astuple, dataclass


@dataclass
class Point:
    x: int


@dataclass
class Named:
    name: str


@dataclass
class Scene:
    things: dict[str, Point] | list[Point] | int
    pair: tuple[Point, int] | None
    row: tuple[Point, ...] | str


def plain(thing: Point | Named) -> dict[str, int] | dict[str, str]:
    return asdict(thing)


print(plain(Point(1)), plain(Named("a")))
for scene in [Scene({"a": Point(1)}, (Point(2), 3), (Point(5),)), Scene([Point(1)], None, "row"), Scene(5, None, ())]:
    print(asdict(scene), astuple(scene))
