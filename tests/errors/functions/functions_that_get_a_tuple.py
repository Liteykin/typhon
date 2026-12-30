"""A tuple with `*` gives a function in a variable other arguments than it takes."""

from collections.abc import Callable


def call(change: Callable[[int, int], int], pair: tuple[int, str], three: tuple[int, int, int]) -> None:
    print(change(*pair))
    print(change(*three))
    print(change(1, *three))
    print(change(1, "a"))


def ask(answer: Callable[[], int], one: Callable[[int], int]) -> None:
    print(answer(1), one(1, 2), one())


call(lambda a, b: a + b, (1, "a"), (1, 2, 3))
ask(lambda: 5, lambda x: x)
