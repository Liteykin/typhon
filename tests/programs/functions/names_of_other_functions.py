"""A name that stands for one function, and then for another one that returns something else."""

from collections.abc import Callable
from functools import partial


def more(n: int) -> int:
    return n + 1


def drawn(n: int) -> str:
    return "g" * n


def half(n: int) -> float:
    return n / 2


def joined(a: int, b: int) -> str:
    return f"{a}-{b}"


def added(a: int, b: int) -> int:
    return a + b


def one_after_the_other() -> None:
    a = more
    print(a(2))
    a = drawn
    print(a(3))
    a = half
    print(a(3))
    a = more
    print(a(4))


def in_branches(is_text: bool) -> None:
    a = more
    print(a(2))
    if is_text:
        a = drawn
        print(a(3))
    else:
        a = half
        print(a(3))


def in_loops() -> None:
    a = more
    for n in range(3):
        print(a(n))
    a = drawn
    for n in range(3):
        print(a(n))
    while True:
        a = half
        print(a(5))
        break


def taken_apart() -> None:
    a, c = more, drawn
    print(a(2), c(2))
    a, c = c, a
    print(a(3), c(3))


def after_an_exception() -> None:
    try:
        a = more
        print(a(3))
        raise ValueError
    except ValueError:
        a = drawn
        print(a(3))


def set_in_a_function(b: Callable[[int], int], c: Callable[[int], int] = more) -> None:
    print(b(1), c(1))
    b: Callable[[int], str] = drawn
    print(b(2), c(3))


def in_comprehensions() -> None:
    a = more
    print([a(n) for n in range(3)])
    a = drawn
    print([a(n) for n in range(3)], sum(len(a(n)) for n in range(4)))


class Number:
    def __init__(self, n: int) -> None:
        self.n = n

    def plain(self) -> int:
        return self.n

    def negative(self) -> int:
        return -self.n


class Text:
    def __init__(self, text: str) -> None:
        self.text = text

    def twice(self) -> str:
        return self.text * 2

    def plain(self) -> str:
        return self.text


def methods() -> None:
    a = Number(4).plain
    print(a())
    a = Number(5).negative
    print(a())
    a = Text("y").twice
    print(a())
    a = Text("z").plain
    print(a())


def classes() -> None:
    a = Number
    print(a(3).plain())
    a = Text
    print(a("c").plain())


class Adder:
    def __init__(self, n: int) -> None:
        self.n = n

    def __call__(self, x: int) -> int:
        return x + self.n


class Repeater:
    def __init__(self, text: str) -> None:
        self.text = text

    def __call__(self, x: int) -> str:
        return self.text * x


def objects() -> None:
    a = Adder(3)
    print(a(1))
    a = Repeater("s")
    print(a(3))
    a = Adder(5)
    print(a(1))


def lambdas() -> None:
    a = lambda: 1
    print(a())
    a = lambda: "text"
    print(a())


def partials() -> None:
    a = partial(added, 1)
    print(a(2))
    a = partial(joined, 1)
    print(a(2))


one_after_the_other()
in_branches(True)
in_branches(False)
in_loops()
taken_apart()
after_an_exception()
set_in_a_function(more)
in_comprehensions()
methods()
classes()
objects()
lambdas()
partials()

outside = more
print(outside(2))
outside = drawn
print(outside(3))
later = Number(7).negative
print(later())
later = Text("end").twice
print(later())
