"""A method through a class that isn't known needs an object, not the class."""


class A:
    def go(self, by: int = 2) -> int:
        return by


class B(A):
    def go(self, by: int = 3) -> int:
        return by * 2


def f(kind: type[A], a: A) -> None:
    print(kind.go(a), kind.go(a, by=5), kind.go(a, missing))


f(B, B())
