"""Functions that raise for the first item that they get."""

from collections.abc import Callable
from typing import Never


def stop(text: str) -> Never:
    raise ValueError(text)


def key(x: int) -> int:
    raise KeyError(x)


def bad(x: int) -> Never:
    raise KeyError(x)


xs = [3, 1, 2]


def tell(f: Callable[[], object]) -> None:
    try:
        print(f())
    except KeyError as e:
        print(e)


tell(lambda: sorted(xs, key=key))
tell(lambda: max(xs, key=key))
tell(lambda: list(map(bad, xs)))
tell(lambda: list(filter(bad, xs)))
tell(lambda: [bad(x) for x in xs])
try:
    xs.sort(key=key)
except KeyError as e:
    print(e)
try:
    print({bad(x): 1 for x in xs})
except KeyError as e:
    print(e)
try:
    print(any(bad(x) for x in xs))
except KeyError as e:
    print(e)
