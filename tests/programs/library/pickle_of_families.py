"""`pickle` with lists and tuples whose objects are of a class or of one below it."""

from dataclasses import dataclass
import pickle


@dataclass
class Shape:
    size: int
    inside: "Shape | None" = None


@dataclass
class Named(Shape):
    name: str = "?"


shapes: list[Shape] = [Shape(1, Named(2, name="two")), Named(3, Shape(4))]
print(pickle.loads(pickle.dumps(shapes)) == shapes)
print(pickle.loads(pickle.dumps((Shape(1), Named(2)))) == (Shape(1), Named(2)))
