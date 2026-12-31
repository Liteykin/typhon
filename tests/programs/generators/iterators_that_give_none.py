"""An iterator whose items are all `None` goes on until it stops."""

from collections.abc import Callable, Iterator


class Twice:
    def __init__(self) -> None:
        self.left = 2

    def __iter__(self) -> "Twice":
        return self

    def __next__(self) -> None:
        if self.left == 0:
            raise StopIteration
        self.left -= 1
        print("left", self.left)


class Results[T]:
    def __init__(self, waiting: list[Callable[[], T]]) -> None:
        self.waiting = waiting

    def __iter__(self) -> Iterator[T]:
        return self

    def __next__(self) -> T:
        if not self.waiting:
            raise StopIteration
        return self.waiting.pop()()


def show() -> None:
    print("show")


def one() -> int:
    return 1


for item in Twice():
    print(item)
else:
    print("over")
print(list(Twice()), [item is None for item in Twice()], len([*Twice()]))
print(list(zip(Twice(), "abc")), list(enumerate(Twice())))
twice = Twice()
print(next(twice), next(twice))
try:
    next(twice)
except StopIteration:
    print("stopped")
print(list(Results([one, one])), list(Results([show, show])))
print(sum(1 for _ in Results([show, show, show])))
