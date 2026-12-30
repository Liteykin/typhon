"""Two bases with code."""


class Base:
    def __init__(self, name: str) -> None:
        self.name = name

    def who(self) -> str:
        return "Base " + self.name


class A(Base):
    def who(self) -> str:
        return "A > " + super().who()

    def only_a(self) -> int:
        return len(self.name)


class B(Base):
    def who(self) -> str:
        return "B > " + super().who()

    def only_b(self) -> int:
        return len(self.name) * 2


class C(A, B):
    def who(self) -> str:
        return "C > " + super().who()


def show(b: B) -> None:
    print(b.who(), b.only_b())


def show_a(a: A) -> None:
    print(a.who(), a.only_a())


c = C("ccc")
print(c.who(), c.only_a(), c.only_b())
show(c)
show(B("b"))
show_a(c)
show_a(A("aa"))
print(isinstance(c, A), isinstance(c, B), isinstance(c, Base))
