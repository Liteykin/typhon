"""A method that a class below replaces, called before that class is there."""


class A:
    def f(self) -> "A":
        return A()


a = A()
print(type(a.f()).__name__)


class B(A):
    def f(self) -> "B":
        return B()


b: A = B()
print(type(b.f()).__name__)
