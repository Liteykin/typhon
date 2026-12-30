"""Wrong uses of `cached_property`."""

from functools import cached_property


class Slim:
    __slots__ = ("n",)

    def __init__(self) -> None:
        self.n = 1

    @cached_property
    def area(self) -> int:
        return self.n


class A:
    def __init__(self) -> None:
        self.n = 1

    @cached_property
    def area(self) -> int:
        return self.n

    @cached_property
    def wrong(self) -> int:
        return "text"

    @cached_property
    def more(self, x: int) -> int:
        return x


a = A()
a.area = "x"
print(A.area)
a.area()
print(a.aera)
