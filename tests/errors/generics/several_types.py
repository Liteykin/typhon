"""Arguments that don't fit to any number of types."""

from collections.abc import Callable


def later[*Ts](do: Callable[[*Ts], None], *args: *Ts) -> None:
    do(*args)


def shows(n: int, text: str) -> None:
    print(n, text)


def exact(*args: *tuple[int, str]) -> None:
    print(args)


class Row[*Ts]:
    def __init__(self, *items: *Ts) -> None:
        self.items = items


later(shows, 1)
later(shows, "a", 2)
later(shows, 1, "a", 3)
exact(1)
exact(1, 2)
xs = [1, 2]
exact(*xs)
row: Row[int, str] = Row(1, 2)


two = Row[int, str](1, "a", 3)


def both[*Ts, *Us](a: tuple[*Ts, *Us]) -> None: ...
