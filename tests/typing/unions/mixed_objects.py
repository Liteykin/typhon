"""Objects of classes that have nothing in common but what their users need."""


class Circle:
    def __init__(self, radius):
        self.name = "circle"
        self.radius = radius

    def area(self):
        return 3.0 * self.radius * self.radius


class Square:
    def __init__(self, side):
        self.name = "square"
        self.side = side

    def area(self):
        return self.side * self.side


class Text:
    def __init__(self, words):
        self.words = words

    def width(self):
        return sum(len(word) for word in self.words)


class Page:
    def __init__(self):
        self.things = []
        self.last = None

    def add(self, thing):
        self.things.append(thing)
        self.last = thing
        return self

    def shapes(self):
        return [thing for thing in self.things if not isinstance(thing, Text)]


def show(shape):
    print(shape.name, shape.area())


def describe(thing):
    if isinstance(thing, Circle):
        return f"round, {thing.radius}"
    if isinstance(thing, Square):
        return f"with corners, {thing.side}"
    return "text of " + str(thing.width())


def pick(n):
    if n % 2 == 0:
        return Circle(float(n))
    return Square(float(n))


def largest(shapes):
    best = None
    for shape in shapes:
        if best is None or shape.area() > best.area():
            best = shape
    return best


page = Page().add(Circle(1.0)).add(Text(["some", "words"])).add(Square(2.0))
for thing in page.things:
    print(describe(thing))
print(len(page.things), page.last is not None)
both = [Circle(1.0), Square(1.5)]
both.append(pick(3))
for shape in both:
    show(shape)
best = largest(both)
if best is not None:
    show(best)
print(sum(shape.area() for shape in both))
