"""`super().value` in a `cached_property`."""

import sys
from functools import cached_property


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    @cached_property
    def value(self) -> int:
        print("A.value")
        return self.n + 1


class B(A):
    @cached_property
    def value(self) -> int:
        print("B.value")
        return super().value * 10


class C(B):
    @cached_property
    def value(self) -> int:
        found = super().value
        return found + 5


for x in [A(len(sys.argv)), B(2), C(3)]:
    print(x.value, x.value, vars(x))
