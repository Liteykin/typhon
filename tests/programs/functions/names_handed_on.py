"""Names that are handed on."""
from typing import Any


def g(size: int, **kwargs: Any) -> None:
    print(size, kwargs)


def f(**kwargs: Any) -> None:
    g(**kwargs)


f(size=3, a=4)
f(size=5)


def told(**kwargs: Any) -> None:
    try:
        g(**kwargs)
    except TypeError as error:
        print(error)


told(a=1)
told(size=1)
told()


class End:
    def __init__(self, **kwargs: Any) -> None:
        super().__init__(**kwargs)


End()
try:
    End(a=1)
except TypeError as error:
    print(error)
