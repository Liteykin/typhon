"""`@overload` versions that don't fit the function, the class above or the call."""

from typing import overload


@overload
def double(x: int) -> int: ...


@overload
def double(x: str) -> str: ...


def double(x: int | str) -> int | str:
    if isinstance(x, int):
        return str(x)
    return x + x


class Base:
    @overload
    def get(self, x: int) -> int: ...

    @overload
    def get(self, x: str) -> str: ...

    def get(self, x: int | str) -> int | str:
        return x


class Below(Base):
    def get(self, x: int | str) -> int | str:
        return x


class Other(Base):
    @overload
    def get(self, x: int) -> str: ...

    @overload
    def get(self, x: str) -> str: ...

    def get(self, x: int | str) -> str:
        return str(x)


print(double(2.5))
print(double())
print(double(1, 2))
kept = double
print(list(map(double, [1, 2])))
print(double(5).upper())
