"""An inner function that uses a variable which nobody sets again after it was made."""

import sys
from collections.abc import Callable


class Value:
    def __init__(self, data: int | float) -> None:
        self.data = data
        self.grad: int | float = 0
        self.back: Callable[[], None] = lambda: None

    def __add__(self, other: Value | int | float) -> Value:
        other = other if isinstance(other, Value) else Value(other)
        out = Value(self.data + other.data)

        def back() -> None:
            self.grad += out.grad
            other.grad += out.grad

        out.back = back
        return out


def twice(text: str | None) -> Callable[[], str]:
    if text is None:
        text = "nothing"
    text = text + "!"
    return lambda: text * 2


def counted(words: list[str]) -> list[Callable[[], str]]:
    made: list[Callable[[], str]] = []
    last = ""
    for word in words:
        word = word.upper()
        size = len(word)
        size += 1

        def show() -> str:
            # These change in the next round, for all of them.
            return f"{word} {size} {last}"

        made.append(show)
        last = word
    return made


def changed(n: int) -> list[int]:
    n += 1
    n *= 2

    def before() -> int:
        return n

    first = before()
    n += 100

    def after() -> int:
        return n * 1000

    return [first, before(), after()]


def shared(n: int) -> list[int]:
    n += 1
    seen = 0
    seen = n

    def add() -> None:
        nonlocal seen
        seen += n

    def read() -> int:
        return seen

    add()
    add()
    return [read(), seen, n]


def nested(n: int | str) -> Callable[[], Callable[[], int]]:
    n = int(n)
    n += 1

    def middle() -> Callable[[], int]:
        def inner() -> int:
            return n + 1

        return inner

    return middle


def caught(text: str) -> Callable[[], str]:
    try:
        value = int(text)
        value += 1
    except ValueError as error:
        said = str(error)
        said = said[:20]
        return lambda: said
    return lambda: str(value)


def tried(text: str) -> Callable[[], int]:
    value = -1
    try:
        value = int(text)
    finally:
        value += 1
        show = lambda: value
    return show


count = len(sys.argv)
a = Value(count)
b = a + 2.5
b.grad = 1
b.back()
print(a.data, a.grad, b.data, b.grad)
print(twice(None)(), twice("a" * count)())
print([show() for show in counted(["one", "three", "five"][: count + 2])])
print(changed(count), shared(count), nested(str(count))()(), nested(count + 1)()())
print(caught(str(count))(), caught("x")(), tried("7")())
