"""A program that has names for some of its types already. Those are used where they fit."""


class Circle:
    def __init__(self, radius):
        self.radius = radius

    def area(self):
        return 3.0 * self.radius * self.radius


class Square:
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side * self.side


type Shape = Circle | Square
Names = dict[str, int]
Point = tuple[float, float]
type Size = float
# Nothing says which other numbers are a size.
limit: Size = 100.0
# This is no name for a type.
calls = []


def count(words):
    found = {}
    for word in words:
        found[word] = found.get(word, 0) + 1
    return found


def show(names):
    for name, number in names.items():
        print(name, number)


def total(shapes):
    return sum(shape.area() for shape in shapes)


def first(shapes, size):
    for shape in shapes:
        if shape.area() > size:
            return shape
    return None


def moved(point, by):
    x, y = point
    return x + by, y + by


def path(start, steps):
    all = [start]
    for _ in range(steps):
        all.append(moved(all[-1], 0.5))
    return all


def call(function):
    calls.append(function())
    return len(calls)


show(count("one two one".split()))
shapes = [Circle(1.0), Square(2.0)]
print(total(shapes), first(shapes, limit) is None, first(shapes, 3.5) is not None)
print(path((0.0, 1.0), 2))
print(call(lambda: 1), call(lambda: 2))
