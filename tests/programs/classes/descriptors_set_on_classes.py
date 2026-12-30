"""Classes that get another descriptor while the program runs."""

import sys


class D:
    def __init__(self, value: int) -> None:
        self.value = value

    def __get__(self, obj: object, owner: type) -> int:
        return self.value


class A:
    d = D(1)


class B(A):
    pass


class C(A):
    d = D(3)


a, b, c = A(), B(), C()
print(a.d, b.d, c.d, A.d, B.d, C.d)
A.d = D(5)
print(a.d, b.d, c.d, A.d, B.d, C.d)
B.d = D(6)
print(a.d, b.d, c.d, A.d, B.d, C.d)


def read(thing: A) -> int:
    return thing.d


print(read(a), read(b), read(c))
