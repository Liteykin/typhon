"""`__init__` calls a method that reads an attribute before it is set."""


class A:
    def __init__(self) -> None:
        self.x = 1
        self.show()
        self.y = 2

    def show(self) -> None:
        print(self.x, self.y)


class B:
    def __init__(self) -> None:
        self.x = 1
        self.load()

    def load(self) -> None:
        if self.x > 3:
            self.z = 5


class C:
    def __init__(self) -> None:
        self.tell()
        self.x = 1

    def tell(self) -> None:
        keep(self)


def keep(c: C) -> None:
    print(c.x)


A()
B()
C()
