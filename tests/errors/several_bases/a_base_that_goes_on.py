"""A method that is called through its class uses `super()`, and that is another class for each object."""


class A:
    def go(self) -> str:
        return "A"


class B(A):
    def go(self) -> str:
        return "B" + super().go()


class C(A):
    def go(self) -> str:
        return "C" + super().go()


class D(B, C):
    pass


def run(x: B) -> str:
    return B.go(x)


print(run(B()), run(D()), B.go(D()), D().go())
