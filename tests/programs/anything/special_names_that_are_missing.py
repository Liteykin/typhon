"""Names with two underscores that some values of an `Any` have, and functions and numbers don't."""

from collections import OrderedDict
from datetime import date, timedelta
from typing import Any


class Cached:
    def __init__(self, inner: Any) -> None:
        self.__wrapped__ = inner

    def __call__(self) -> int:
        return 1


class Tool:
    def __init__(self) -> None:
        self.__version__ = "1.0"
        self.__module__ = "own"

    def run(self) -> None: ...


def plain() -> int:
    return 2


def unwrap(value: Any) -> Any:
    while True:
        try:
            value = value.__wrapped__
        except AttributeError as error:
            print(error)
            return value


def version(value: Any) -> str:
    try:
        return str(value.__version__)
    except AttributeError as error:
        return str(error)


def module(value: Any) -> None:
    try:
        print(value.__module__)
    except AttributeError as error:
        print(error)


print("found", type(unwrap(Cached(Cached(plain)))).__name__)
print(version(Tool()), version(plain), version(Tool().run), version(3), sep="\n")
module(Tool())
module(range(3))
module("text")
module(ValueError("a"))
module(date(2026, 12, 31))
module(timedelta(1))
module(OrderedDict([("a", 1)]))
