"""`partial` with names, placeholders, functions inside of functions and methods."""

from functools import Placeholder, partial, partialmethod


def show(a: int, b: int = 2, *, sep: str = "-", end: str = ".") -> str:
    return f"{a}{sep}{b}{end}"


def around(a: int) -> str:
    def inner(b: int, c: int) -> str:
        return f"{a} {b} {c}"

    def outer(show: int) -> str:
        return partial(inner, show)(3)

    return outer(2) + partial(inner, c=5)(4)


class Lamp:
    def __init__(self) -> None:
        self.state = "off"

    def set(self, state: str, times: int = 1, *, loud: bool = False) -> None:
        self.state = state * times
        if loud:
            print("set", self.state)

    on = partialmethod(set, "on")
    twice = partialmethod(set, times=2, loud=True)


second = partial(show, Placeholder, 7)
print(second(5), around(1))
print(partial(show, 1)(2), partial(show, 1, sep="_")(b=3))
lamp = Lamp()
lamp.on()
print(lamp.state)
lamp.twice("a")
print([partial(pow, 2)(x) for x in range(4)], partial(int, base=2)("101"))
