"""`isinstance` tells an object with `__call__` from a function, wherever both can be."""

from typing import Any, Callable


class Own:
    def __init__(self, x: int) -> None:
        self.x = x

    def __call__(self, q: int, *many: int, r: int = 1) -> int:
        return q + r + self.x


class Other:
    def __call__(self, text: str) -> str:
        return text * 2


def plain(a: int, b: str = "x") -> int:
    return a


def short() -> str:
    return "short"


def about(object: object) -> str:
    if isinstance(object, Own):
        return f"own {object.x}"
    if isinstance(object, (Other, str)):
        return f"other {object if isinstance(object, str) else object('ab')}"
    if callable(object):
        return "function"
    return "something else"


def show(of: Callable[..., Any]) -> None:
    print(about(of))


show(plain)
show(short)
show(Own(1))
show(Other())
show(Own(2).__call__)
print(about(3), about("text"), about(plain), about(Own(3)))
