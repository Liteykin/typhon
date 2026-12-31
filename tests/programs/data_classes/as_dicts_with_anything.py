"""`asdict` and `astuple` of a data class with fields that can hold anything."""

import json
from dataclasses import asdict, astuple, dataclass, field
from typing import Any


@dataclass
class Point:
    x: int
    y: int = 0


@dataclass
class Place:
    name: str
    inside: dict[str, Any]


@dataclass
class Box:
    any: Any
    thing: object = None
    many: list[Any] = field(default_factory=list)
    row: tuple[Any, ...] = ()
    pair: tuple[int, Any] = (0, None)
    maybe: list[Any] | None = None


@dataclass
class Around:
    boxes: list[Box]
    points: dict[str, Point | None]


place = Place("a", {"b": 1, "c": [1, {"d": None}], "e": 2.5})
whole = asdict(place)
print(whole, astuple(place))
print(json.dumps(whole))

# What is made is a copy, down to what is in an `Any`.
inside = whole["inside"]
if isinstance(inside, dict):
    inside["c"].append(3)
    print(place.inside["c"], inside["c"])

print(asdict(Box(1)), astuple(Box("text")))
print(asdict(Box([Point(1)], Point(2), [Point(3), 4], (Point(5), "b"), (6, Point(7)), [Point(8)])))
print(astuple(Box([Point(1)], Point(2), [Point(3), 4], (Point(5), "b"), (6, Point(7)), [Point(8)])))
print(asdict(Box({"a": Point(1, 2)}, (Point(3), [Point(4)]), maybe=[])))
print(astuple(Box({"a": Point(1, 2)}, {1, 2}, maybe=[None])))

around = Around([Box(Box(Point(1))), Box(place)], {"a": Point(1), "b": None})
print(asdict(around))
print(astuple(around))
