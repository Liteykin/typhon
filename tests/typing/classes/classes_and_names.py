"""Classes that are passed to functions and kept in a dictionary under a name."""


class Shape:
    def __init__(self, size):
        self.size = size

    def area(self):
        return 0


class Square(Shape):
    def area(self):
        return self.size * self.size


class Line(Shape):
    pass


def build(kind, size):
    return kind(size)


def build_all(kinds, size):
    return [kind(size) for kind in kinds]


KINDS = {"square": Square, "line": Line}

print(build(Square, 3).area(), build(Line, 3).area())
print([shape.area() for shape in build_all([Square, Line], 4)])
print(KINDS["square"](5).area())


def options():
    return dict(width=3, height=4)


def merged(first, more):
    result = dict(first)
    result.update(more)
    result.update(depth=5)
    return result


def names():
    d = {}
    d.update(a="x", b="y")
    return d


print(options(), merged(options(), {"width": 7}), names())
