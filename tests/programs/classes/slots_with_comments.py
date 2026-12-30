"""`__slots__` can be a dictionary that says something about each attribute."""


class Point:
    __slots__ = {"x": "how far right", "y": None}

    def __init__(self) -> None:
        self.x = 1
        self.y = 2


point = Point()
print(point.x, point.y, Point.__slots__)
