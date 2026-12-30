"""Methods of `__dict__` that depend on which attributes an object has at the moment."""


class Point:
    def __init__(self) -> None:
        self.x = 1
        self.y = "a"


point = Point()
point.__dict__.popitem()
point.__dict__.clear()
print(point.__dict__.setdefault("x", 5))
