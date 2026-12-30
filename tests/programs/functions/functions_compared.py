"""Functions and methods with `==`, `is` and `in`, and as keys."""

from collections.abc import Callable


class Bus:
    def __init__(self) -> None:
        self.callbacks: list[Callable[[int], None]] = []

    def on(self, callback: Callable[[int], None]) -> None:
        if callback not in self.callbacks:
            self.callbacks.append(callback)

    def off(self, callback: Callable[[int], None]) -> None:
        self.callbacks.remove(callback)

    def send(self, value: int) -> None:
        for callback in list(self.callbacks):
            callback(value)


class View:
    def __init__(self, name: str) -> None:
        self.name = name

    def update(self, value: int) -> None:
        print(self.name, value)


def shout(value: int) -> None:
    print("!", value)


def make(prefix: str) -> Callable[[int], None]:
    def inner(value: int) -> None:
        print(prefix, value)

    return inner


def plain() -> Callable[[int], None]:
    def inner(value: int) -> None:
        print("plain", value)

    return inner


def same(a: Callable[[int], None], b: Callable[[int], None]) -> tuple[bool, bool]:
    return a == b, a is b


def main() -> None:
    bus, a, b = Bus(), View("a"), View("b")
    bus.on(a.update)
    bus.on(a.update)
    bus.on(b.update)
    bus.on(shout)
    bus.on(shout)
    one, two = make("x"), make("x")
    bus.on(one)
    bus.on(two)
    bus.on(one)
    bus.send(1)
    bus.off(a.update)
    bus.off(shout)
    bus.off(one)
    bus.send(2)
    print(same(shout, shout), same(a.update, a.update)[0], same(a.update, b.update), same(one, two), same(one, one))
    p, q = plain(), plain()
    print(same(p, q), same(p, p), same(p, one))
    f = lambda value: print("l", value)
    g = lambda value: print("l", value)
    bus.on(f)
    bus.on(g)
    bus.on(f)
    print(len(bus.callbacks))
    table = {shout: "shout", one: "one"}
    print(table[shout], table[one], two in table, len({shout, shout, one, two, one}))
    print(a.update == a.update, shout is shout, one == two)


main()
