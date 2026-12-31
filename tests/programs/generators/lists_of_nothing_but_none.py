"""Lists, sets, dictionaries and tuples whose parts are always `None`, given to places that take more than that."""

from collections.abc import Callable, Iterator
from contextlib import contextmanager, nullcontext
from typing import NamedTuple


class Quiet:
    def __init__(self, count: int = 2) -> None:
        self.count = count

    def __getitem__(self, index: int) -> None:
        if index >= self.count:
            raise IndexError(index)


def pause(count: int = 2) -> Iterator[None]:
    for _ in range(count):
        yield


def nothing(number: int) -> None:
    pass


def show(a: int | None, b: int | None) -> None:
    print(a, b)


def show_text(a: int | None, b: str | None = "b") -> None:
    print(a, b)


def show_all(*items: float | None) -> None:
    print(items, len(items))


class Pair(NamedTuple):
    a: int | None
    b: float | None = 1.5


class Shower:
    def show(self, a: int | None, b: "Pair | None" = Pair(1)) -> None:
        print(a, b)


def give_to_parameters() -> None:
    show(*Quiet())
    show(*pause())
    show(*map(nothing, [1, 2]))
    show(1, *pause(1))
    show_text(1, *pause(1))
    show_text(1, *pause(0))
    show_text(*Quiet())
    show_all(*pause(3))
    show_all(*Quiet(0))
    print(Pair(*pause()), Pair(*Quiet(1)))
    Shower().show(*pause(1))
    Shower().show(*Quiet())


def sort() -> None:
    print(sorted(Quiet(), key=str), sorted(pause(3), key=lambda item: 0))
    print(sorted(map(nothing, [1, 2]), key=repr, reverse=True))
    print([min(pause(), key=lambda item: 0)], [max(Quiet(), key=str)])


def later(give: Callable[[], None]) -> None:
    print(give())


def nest() -> None:
    print([[(lambda: item)()] for item in Quiet()])
    print([{1: (lambda: item)()} for item in Quiet()])
    print([{(lambda: item)(): 1} for item in Quiet()])
    print([({(lambda: item)()}, [(lambda: item)()]) for item in Quiet()])
    print({number: [item for item in Quiet()] for number in range(2)})
    for item in pause(1):
        later(lambda: item)


def look_inside() -> None:
    items: list[str | None] = list(pause(3))
    print(items, len(items), items[0], items[-1], items[1:], items == [None] * 3)
    print(None in items, items.count(None), items.index(None), items == list(pause(2)))
    print(set(items), tuple(items), dict.fromkeys("ab", items[0]), dict(zip("ab", pause())))
    print({item for item in Quiet()}, {item: 1 for item in Quiet()}, {number: item for number, item in enumerate(Quiet())})
    found: list[int | None] = [1]
    found.extend(pause(1))
    found += [item for item in pause(1)]
    print(found, items.pop(), items)


@contextmanager
def around() -> Iterator[None]:
    print("in")
    yield
    print("out")


def use_a_manager() -> None:
    kept: int | None = 5
    print(kept)
    with around() as kept:
        print(kept, kept is None)
    print(kept)
    with nullcontext() as kept:
        print(kept)
    text: str | None = "text"
    with around() as text:
        print(text)


give_to_parameters()
sort()
nest()
look_inside()
use_a_manager()
