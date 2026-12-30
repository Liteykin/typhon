"""Methods called by the name of their class, with several bases."""
import sys


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def show(self) -> str:
        return f"A{self.n}"

    def twice(self) -> str:
        return self.show() * 2


class B:
    label = "b"

    def show(self) -> str:
        return "B" + self.label

    def other(self) -> str:
        return "other " + self.show()


class C(A, B):
    label = "c"

    def show(self) -> str:
        return A.show(self) + B.show(self) + super().show()


class D(B, A):
    def __init__(self, n: int) -> None:
        A.__init__(self, n + 1)

    def show(self) -> str:
        return B.show(self) + "/" + A.show(self)


n = len(sys.argv)
for thing in (C(n), D(n)):
    print(thing.show(), thing.twice(), thing.other())
    print(A.show(thing), B.show(thing), A.twice(thing), B.other(thing))


def ask(a: A) -> str:
    return A.show(a) + A.twice(a)


print(ask(A(3)), ask(C(4)), ask(D(5)))
print(list(map(A.show, [A(1), C(2), D(3)])))
