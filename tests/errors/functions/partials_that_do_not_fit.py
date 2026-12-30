"""`partial` and `partialmethod` with arguments that nobody can put together before the program runs."""

from collections.abc import Iterator
from functools import Placeholder, partial, partialmethod


def show(a: int, b: int = 2, **others: int) -> str:
    return f"{a} {b} {others}"


more = {"c": 3}
second = partial(show, Placeholder, 7)
print(second())
print(partial(show, 1, c=2)(**more))
print(partial(show, b=print(1))(1, b=print(2)))


class Lamp:
    def set(self, state: int, *rest: int) -> None:
        pass

    def each(self) -> Iterator[int]:
        yield 1

    def plain(self, a: int, b: int) -> None:
        pass

    computed = partialmethod(set, len("abc"))
    any = partialmethod(set, 1)
    one = partialmethod(each)
    many = partialmethod(plain, 1, 2, 3)
    other = partialmethod(plain, c=1)
    first = partialmethod(plain, a=1)


lamp = Lamp()
lamp.first(2)
