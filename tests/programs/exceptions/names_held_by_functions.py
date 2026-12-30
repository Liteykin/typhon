"""Exceptions that functions inside of functions hold, and others with the same name outside."""

from collections.abc import Callable


def held(text: str) -> Callable[[], str]:
    try:
        print(int(text))
    except ValueError as error:
        kept = error
        ask = lambda: str(error)
        print(ask())
        return lambda: str(kept)
    return lambda: text


for text in ("one", "2"):
    print(held(text)())

try:
    print(int("three"))
except ValueError as error:
    print(error)

try:
    print(int("four"))
except ValueError as error:
    show = lambda: str(error)
    print(show())
