"""`return` in a `with` whose manager is a function, also in an `__init__`."""

from contextlib import contextmanager
from typing import Iterator


@contextmanager
def gives(number: int) -> Iterator[int]:
    yield number
    print("after", number)


class Counter:
    def __init__(self, stops: bool) -> None:
        self.count = 1
        with gives(1) as number:
            self.count = number + 1
            if stops:
                return
        self.count = 9


def nothing() -> None:
    with gives(2):
        return


print(Counter(True).count, Counter(False).count, nothing())
