"""print given together with what it prints, as a function for later."""

import atexit
from typing import Callable


def show(*values: object, sep: str = " ") -> None:
    print(*values, sep=sep)


def twice[**P](function: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> None:
    function(*args, **kwargs)
    function(*args, **kwargs)


def each(function: Callable[[int], None], items: list[int]) -> None:
    for item in items:
        function(item)


atexit.register(show, "own", 1, sep="-")
atexit.register(print, "last", 1.5, [1], sep="+")
atexit.register(print)
twice(show, 1, 2.5)
twice(print, "x", 2)
twice(print, "x", 2, end=";")
each(print, [1, 2])
each(show, [3])
