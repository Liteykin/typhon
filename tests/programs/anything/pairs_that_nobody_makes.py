"""An `Any` that could only be a pair with another `Any` inside."""

from typing import Any


def show(x: Any) -> None:
    print(x)


def pass_on(xs: tuple[str, Any]) -> None:
    show(xs)


def in_order(xs: list[tuple[str, Any]]) -> None:
    print(sorted(xs))


print("nobody calls them")
