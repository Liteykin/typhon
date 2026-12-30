"""Which `__init__` and `super()` comes next in a line of several bases."""


class Base:
    def __init__(self) -> None:
        print("Base")
        self.name = "base"

    def hello(self) -> str:
        return "Base.hello"


class A(Base):
    def __init__(self) -> None:
        print("A")
        super().__init__()
        self.a = 1

    def hello(self) -> str:
        return "A>" + super().hello()


class B(Base):
    def __init__(self) -> None:
        print("B")
        super().__init__()
        self.b = 2.5

    def hello(self) -> str:
        return "B>" + super().hello()


class C(A, B):
    def __init__(self) -> None:
        print("C")
        super().__init__()
        self.c = "c"

    def hello(self) -> str:
        return "C>" + super().hello()


def show(b: B) -> None:
    print(b.b, b.name, b.hello())


c = C()
print(c.a, c.b, c.c, c.name)
print(c.hello())
show(c)
show(B())
print(isinstance(c, B), isinstance(c, A), issubclass(C, B))
