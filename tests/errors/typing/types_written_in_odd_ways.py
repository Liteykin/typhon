"""Annotations with shapes that no type has."""

from collections.abc import Callable, Generator, Iterator


def a(x: tuple[()], y: tuple) -> None:
    print(x, y)


def b(x: list[int, str]) -> None:
    print(x)


def c(x: Callable[int, str]) -> None:
    print(x)


def d(x: Callable[[int]]) -> None:
    print(x)


def e(x: dict[str]) -> None:
    print(x)


def f(x: 5) -> None:
    print(x)


def g(x: int or str) -> None:
    print(x)


def h(x: [int]) -> None:
    print(x)


def i(x: list) -> None:
    print(x)


def j(x: int | 5) -> None:
    print(x)


def k(x: nothing.at_all) -> None:
    print(x)


def l(x: str[int]) -> None:
    print(x)


def m(x: Generator[int]) -> None:
    print(x)


def n(x: Iterator[int, str]) -> None:
    print(x)


def o(x: print) -> None:
    print(x)
