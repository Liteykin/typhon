from dataclasses import InitVar, dataclass, fields, replace


class Plain:
    pass


@dataclass(frozen=True)
class Point:
    x: int


@dataclass(frozen=True)
class Solid(Point):
    y: int = 2

    def __post_init__(self) -> None:
        super().__setattr__("x", self.x + 1)


class Below(Point):
    pass


@dataclass
class Scaled:
    x: int
    scale: InitVar[int]


print(fields(3), fields(Plain()), fields(Plain))
Below(1).x = 3
Point(1).__setattr__("x", 3)
print(replace(Scaled(1, 2), x=3), Scaled(1, 2).scale)
print(isinstance(Plain(), type))
