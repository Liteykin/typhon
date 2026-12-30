"""Objects with `__call__` where a `Callable` or a protocol is wanted."""

from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Protocol


class Counter:
    def __init__(self) -> None:
        self.count = 0

    def __call__(self, x: int) -> int:
        self.count += 1
        return x + self.count


class Loud(Counter):
    def __call__(self, x: int) -> int:
        print("loud")
        return super().__call__(x) * 10


@dataclass(frozen=True)
class Scale:
    by: int

    def __call__(self, x: int, extra: int = 0) -> int:
        return x * self.by + extra


def apply(f: Callable[[int], int], xs: list[int]) -> list[int]:
    return [f(x) for x in xs]


counter = Counter()
print(apply(counter, [1, 2, 3]), counter.count)
print(apply(Scale(3), [1, 2, 3]), apply(lambda x: x - 1, [1, 2]), apply(abs, [-1, 2]))
print(apply(Loud(), [1]))
steps: list[Callable[[int], int]] = [counter, Scale(2), abs, lambda x: x * x]
value = 3
for step in steps:
    value = step(value)
    print(value)
print(list(map(Scale(2), [1, 2])), sorted([3, -5, 1], key=Scale(-1)), max([1, 2], key=Scale(-1)))
maybe: Callable[[int], int] | None = Scale(4) if value > 2 else None
print(maybe(5) if maybe is not None else None)
calls: dict[str, Callable[[int], int]] = {"scale": Scale(5), "count": Counter()}
print({name: call(1) for name, call in calls.items()})


class Button:
    def __init__(self, handler: Callable[[int], int]) -> None:
        self.handler = handler

    def press(self) -> int:
        return self.handler(7)


print(Button(Scale(2)).press(), Button(counter).press(), Button(abs).press())
print([Scale(1), Scale(2)], Scale(1) == Scale(1), Scale(1)(2, extra=5))


class Reader(Protocol):
    def read(self) -> str: ...


class Closer(Protocol):
    def close(self) -> None: ...


class ReadCloser(Reader, Protocol):
    closed: bool

    def close(self) -> None: ...

    def read_twice(self) -> str:
        return self.read() + self.read()


class File:
    def __init__(self, text: str) -> None:
        self.text = text
        self.closed = False

    def read(self) -> str:
        return self.text

    def close(self) -> None:
        self.closed = True

    def read_twice(self) -> str:
        return "file " + self.text


class Real(ReadCloser):
    def __init__(self) -> None:
        self.closed = False

    def read(self) -> str:
        return "real"

    def close(self) -> None:
        self.closed = True
        print("closed")


def use(r: ReadCloser) -> str:
    text = r.read_twice()
    shut(r)
    return f"{read(r)} {text} {r.closed}"


def read(r: Reader) -> str:
    return r.read()


def shut(c: Closer) -> None:
    c.close()


print(use(File("x")), use(Real()))
print(read(File("only")))
things: dict[str, Reader] = {"a": File("1"), "b": Real()}
print(sorted((name, thing.read()) for name, thing in things.items()))
