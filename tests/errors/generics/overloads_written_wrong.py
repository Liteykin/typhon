"""`@overload` alone, without a function, or with other parameters."""

from typing import overload


@overload
def double(x: int) -> int: ...


@overload
def double(x: str) -> str: ...


def double(x: int | str) -> int | str:
    if isinstance(x, int):
        return str(x)
    return x + x


@overload
def alone(x: int) -> int: ...


@overload
def less(x: int) -> int: ...


@overload
def less(y: str) -> str: ...


def less(x: int, z: int) -> int:
    return x


@overload
def silent(x: int): ...


def silent(x: int) -> int:
    return x


@overload
def more(x: int, y: int = 1) -> int: ...


def more(x: int, y: int) -> int:
    return x + y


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


class Thing:
    @overload
    def __init__(self, x: int) -> None: ...

    @overload
    def __init__(self, x: str) -> None: ...

    def __init__(self, x: int | str) -> None:
        self.x = x


def around() -> None:
    @overload
    def inner(x: int) -> int: ...

    def inner(x: int) -> int:
        return x


@overload
def made(x: int, xs: list[int] = ...) -> int: ...


def made(x: int, xs: list[int] = [1]) -> int:
    return x
