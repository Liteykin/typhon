"""`@overload` with brackets in its defaults, `*args`, and code between the versions of a class."""

from typing import overload


@overload
def pick(a: int, b: int = max(1, 2), *rest: int) -> int: ...
@overload
def pick(a: str, b: int = [2, 1][0], *rest: int) -> str: ...
def pick(a: int | str, b: int = 2, *rest: int) -> int | str:
    if isinstance(a, int):
        return a + b + sum(rest)
    return a * b


@overload
def shown(
    a: int,
) -> int:
    if True:
        ...


@overload
def shown(a: str) -> str:
    """Only for texts."""


def shown(a: int | str) -> int | str:
    return a


print(pick(1), pick("a"), pick(1, 3, 5, 6), shown(5) + 1, shown("b") + "c")
