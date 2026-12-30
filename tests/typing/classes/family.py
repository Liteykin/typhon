"""A small tree of classes: common bases, `isinstance`, methods that replace others."""


class Shape:
    def area(self):
        raise NotImplementedError

    def scaled(self, factor):
        raise NotImplementedError

    def describe(self):
        return f"{type(self).__name__} with area {self.area():.2f}"

    def __lt__(self, other):
        return self.area() < other.area()


class Rectangle(Shape):
    def __init__(self, width, height):
        self.width = width
        self.height = height

    def area(self):
        return self.width * self.height

    def scaled(self, factor):
        return Rectangle(self.width * factor, self.height * factor)


class Square(Rectangle):
    def __init__(self, side):
        super().__init__(side, side)


class Circle(Shape):
    def __init__(self, radius):
        self.radius = radius

    def area(self):
        return 3.14159 * self.radius**2

    def scaled(self, factor):
        return Circle(self.radius * factor)


class Group(Shape):
    def __init__(self, name):
        self.name = name
        self.members = []
        self.parent = None

    def add(self, member):
        self.members.append(member)
        if isinstance(member, Group):
            member.parent = self
        return self

    def area(self):
        return sum(m.area() for m in self.members)

    def scaled(self, factor):
        group = Group(self.name + "'")
        for member in self.members:
            group.add(member.scaled(factor))
        return group

    def depth(self):
        return 0 if self.parent is None else self.parent.depth() + 1


def corners(shape):
    if isinstance(shape, Rectangle):
        return 4
    if isinstance(shape, Group):
        return sum(corners(member) for member in shape.members)
    return 0


def largest(shapes):
    best = None
    for shape in shapes:
        if best is None or best < shape:
            best = shape
    return best


inner = Group("inner").add(Circle(1.0)).add(Square(2.0))
outer = Group("outer").add(Rectangle(1.5, 2.0)).add(inner)
for shape in [inner, outer, outer.scaled(2.0), Square(1.0)]:
    print(shape.describe(), corners(shape))
found = largest(outer.members)
if found is not None:
    print(found.describe(), inner.depth(), outer.depth())
