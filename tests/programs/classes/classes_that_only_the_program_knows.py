"""Sets of objects from below, making objects of a class that is a value, and class attributes of one of several classes."""


class Base:
    def __init__(self, x: int = 1) -> None:
        self.x = x


class Below(Base):
    def __init__(self) -> None:
        self.x = 5


class Other(Base):
    pass


xs: set[Base] = set([Below(), Base()])
print(sorted(x.x for x in xs))
below = {Below()}
ys: set[Base] = set(below)
print(len(ys), sorted(x.x for x in ys))


def make(kind: type[Base]) -> Base:
    return kind()


print(make(Base).x, make(Below).x, make(Other).x)


class Shared:
    count = 0
    names: list[str] = []


class A(Shared):
    count = 5


class B(Shared):
    names = ["b"]


def both(x: A | B) -> None:
    print(x.count, x.names)
    print(type(x).count, type(x).names)


both(A())
both(B())
A.count += 1
both(A())
