"""Changing all attributes of an object at once through its dictionary."""


class Point:
    def __init__(self) -> None:
        self.x = 1
        self.name = "a"


point = Point()
point.__dict__.popitem()
point.__dict__.clear()
point.__dict__.setdefault("x", 5)
