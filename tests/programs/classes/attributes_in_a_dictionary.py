"""The attributes of an object as a dictionary: `vars(x)` and `x.__dict__`."""

import json
from dataclasses import dataclass, field
from typing import Any


class Shape:
    def __init__(self, name: str) -> None:
        self.name = name
        self.set_size(2)

    def set_size(self, size: int) -> None:
        self.size = size

    def __repr__(self) -> str:
        return f"{type(self).__name__}({self.__dict__})"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Shape) and self.__dict__ == other.__dict__


class Circle(Shape):
    def __init__(self, radius: float) -> None:
        self.radius = radius
        super().__init__("circle")
        if radius > 1:
            self.is_big = True
        else:
            self.is_big = False


@dataclass
class Point:
    x: int
    y: int = 2
    total: int = field(init=False)
    tags: list[str] = field(default_factory=list)

    def __post_init__(self) -> None:
        self.total = self.x + self.y


class Broken(Exception):
    def __init__(self, code: int) -> None:
        super().__init__("broken")
        self.code = code


class Empty:
    pass


circle = Circle(1.5)
print(circle, Shape("a"), Shape("a") == Shape("a"), Shape("a") == Shape("b"))
print(vars(circle), vars(Point(1)), Point(1, 3, ["a"]).__dict__)
print(vars(Broken(3)), vars(Empty()))
shown = vars(circle)
circle.radius = 0.5
print(shown, len(shown), "radius" in shown, "x" in shown, shown["name"], shown.get("x"), shown.get("size"))
for key, value in vars(circle).items():
    print(key, value)
print(list(shown), sorted(vars(circle)), list(shown.values()))
vars(circle)["size"] = 7
circle.__dict__["name"] = "round"
print(circle.size, vars(circle)["name"])
print("{x} {y}".format(**vars(Point(4))), {**vars(Point(1)), "z": 1}, dict(vars(Point(1))))
print("%(x)s" % vars(Point(5)), shown == {"a": 1}, shown | {"k": 1})
shapes: list[Shape] = [circle, Shape("b")]
print([vars(shape) for shape in shapes])


class Sizes:
    def __init__(self) -> None:
        self.a, self.b = 1, 2
        for _ in range(2):
            self.a += 1


def show(options: dict[str, Any]) -> None:
    print(sorted(options.items()))


show(dict(vars(Sizes())))
print(json.dumps(dict(vars(Point(1)))))
