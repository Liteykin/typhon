"""The methods of a class say what the type parameters of a protocol are."""

from typing import Protocol, Callable, Iterator


class Gives[T](Protocol):
    def give(self) -> T: ...


class Enters[T](Protocol):
    def __enter__(self) -> T: ...
    def __exit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> bool | None: ...


class Has[T](Protocol):
    items: list[T]


class Two[K, V](Protocol):
    def first(self) -> K: ...
    def rest(self) -> dict[K, V]: ...


class Timer:
    def __init__(self) -> None:
        self.items = ["a"]

    def give(self) -> int:
        return 4

    def __enter__(self) -> str:
        return "in"

    def __exit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> None:
        print("out", value)

    def first(self) -> str:
        return "f"

    def rest(self) -> dict[str, float]:
        return {"f": 1.5}


class Box[T]:
    def __init__(self, x: T) -> None:
        self.x = x

    def give(self) -> T:
        return self.x


def f[T](m: Gives[T]) -> T:
    return m.give()


def g[T](m: Enters[T]) -> T:
    with m as x:
        return x
    raise ValueError


def h[T](m: Has[T]) -> T:
    return m.items[0]


def two[K, V](m: Two[K, V]) -> V:
    return m.rest()[m.first()]


print(f(Timer()) + 1, g(Timer()), h(Timer()) + "b", two(Timer()) * 2, f(Box("x")), f(Box([1])))
print(g(open(__file__)).closed)


class Runs[T](Protocol):
    def run(self) -> T: ...


class Speaks:
    def run(self) -> None:
        print("runs")


def run(what: Runs[None]) -> None:
    what.run()


run(Speaks())
