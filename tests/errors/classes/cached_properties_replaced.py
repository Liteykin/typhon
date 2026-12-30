"""Something else under the name of a `cached_property`."""

from functools import cached_property


class A:
    @cached_property
    def area(self) -> int:
        return 1


class B(A):
    @property
    def area(self) -> int:
        return 2


class C:
    def __init__(self) -> None:
        self.area = 5

    @cached_property
    def area(self) -> int:
        return 1


class D(A):
    def __init__(self) -> None:
        self.area = 5


class E(A):
    area = 5


class F(A):
    def area(self) -> int:
        return 1


print(B().area, C().area, D().area)
