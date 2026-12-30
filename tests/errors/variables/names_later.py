"""`__import__` and other built-in functions that aren't supported."""


class Point:
    def __init__(self, x: int) -> None:
        self.x = x


point = Point(1)
print(getattr(point, "x"), hasattr(point, "y"), id(point))
setattr(point, "x", 2)
print(issubclass(Point, object), __import__("sys"), getattr)
delattr(point, "x")
raise BaseExceptionGroup("all", [KeyboardInterrupt()])
print(slice(1, 2), complex(1, 2))
