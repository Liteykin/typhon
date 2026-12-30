"""Changing properties and attributes in place, also where only the program knows the class."""


class Base:
    def __init__(self) -> None:
        self.kept = 1

    @property
    def size(self) -> int:
        return self.kept

    @size.setter
    def size(self, value: int) -> None:
        self.kept = value


class Double(Base):
    @property
    def size(self) -> int:
        return self.kept * 2

    @size.setter
    def size(self, value: int) -> None:
        print("set", value)
        self.kept = value


for x in [Base(), Double()]:
    x.size += 3
    x.size *= 2
    print(x.size, x.kept)


class Point:
    def __init__(self) -> None:
        self.x = 1
        self.y = 2


a = Point()
a.__dict__["x"] = 5
a.__dict__["x"] += 5
print(a.x, a.__dict__)
for name in ["x", "y"]:
    a.__dict__[name] = 7
print(a.x, a.y)


class First:
    @property
    def size(self) -> int:
        return 5

    @property
    def name(self) -> str:
        return "base"


class Second(First):
    @property
    def size(self) -> int:
        return super().size + 1

    def name2(self) -> str:
        return super().name + "!"


class Third(Second):
    @property
    def size(self) -> int:
        return super().size * 2


print(Second().size, Third().size, Third().name2())
