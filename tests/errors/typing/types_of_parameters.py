"""Types that need others inside, and those that only mean something at another place."""

from collections.abc import Callable, Iterable, Iterator, Mapping, MutableMapping, Sequence
from typing import ParamSpec, TypeIs, TypeVar

P = ParamSpec("P")


def f(
    a: list,
    b: dict,
    c: set,
    d: tuple,
    e: Callable,
    f: Iterable,
    g: Mapping,
    h: Mapping[str],
    i: MutableMapping[int, int, int],
    j: Sequence,
    k: Iterator,
    l: Callable[int],
    m: Callable[int, int],
    n: type[int] | int,
    o: dict[str],
) -> None:
    pass


def keep(x: Iterator[int]) -> list[Iterator[int]]:
    kept: list[Iterator[int]] = [x]
    return kept


def g(x: P.args, y: Callable[P, int]) -> None:
    pass


def h() -> TypeIs[int]:
    return True


def i(x: 5, z: [int], u: int if True else str) -> None:
    pass
