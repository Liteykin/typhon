"""Classes whose `__iter__` returns their own object and says that it is an `Iterator`."""
from __future__ import annotations

from collections.abc import Iterator


class Count:
    def __init__(self, end: int) -> None:
        self.end = end
        self.now = 0

    def __iter__(self) -> Iterator[int]:
        """Starts again."""
        self.now = 0
        return self

    def __next__(self) -> int:
        if self.now == self.end:
            raise StopIteration
        self.now += 1
        return self.now


class Tens(Count):
    def __next__(self) -> int:
        return super().__next__() * 10


class Rest[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items

    def __iter__(self) -> Iterator[T]:
        return self

    def __next__(self) -> T:
        if not self.items:
            raise StopIteration
        return self.items.pop()


class Either:
    def __init__(self, is_empty: bool) -> None:
        self.is_empty = is_empty

    def __iter__(self) -> Iterator[str]:
        if self.is_empty:
            return self
        self.is_empty = True
        return self

    def __next__(self) -> str:
        raise StopIteration("nothing")


count = Count(3)
print(list(count), list(count), sum(Tens(4)), max(Tens(2)), 2 in count, next(count))
for number in count:
    if number == 2:
        break
print(next(count), next(count, None))
print([*Rest([1, 2, 3])], [*Rest(["a", "b"])], dict(zip(Count(2), Rest(["x", "y"]))))
print(list(Either(False)), iter(count) is count, isinstance(count, Iterator))
several: list[Count] = [Count(1), Tens(1)]
print([number for one in several for number in one])
