"""One object for the whole program."""
from typing import Self


class Config:
    _instance: "Config | None" = None

    def __new__(cls) -> "Config":
        if cls._instance is None:
            print("first")
            cls._instance = super().__new__(cls)
        return cls._instance

    def __init__(self) -> None:
        print("init")
        self.values: dict[str, int] = {}


a = Config()
a.values["x"] = 1
b = Config()
print(a is b, b.values)


class Point:
    def __new__(cls, x: int, y: int) -> Self:
        print("new", cls.__name__, x, y)
        return super().__new__(cls)

    def __init__(self, x: int, y: int) -> None:
        print("init", x, y)
        self.x = x
        self.y = y


class Point3(Point):
    def __init__(self, x: int, y: int) -> None:
        super().__init__(x, y)
        self.z = x + y


def arg(n: int) -> int:
    print("arg", n)
    return n


p, q = Point(arg(1), arg(2)), Point3(y=arg(3), x=arg(4))
print(p.x, p.y, q.x, q.y, q.z, type(q).__name__)
