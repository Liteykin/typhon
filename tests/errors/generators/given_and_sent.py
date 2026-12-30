"""`yield from`, `send` and `return` with other types than the function promises."""

from collections.abc import Generator, Iterator


def numbers() -> Generator[int, str, int]:
    got = yield 1
    print(got)
    return 5


def f() -> Generator[int, int, int]:
    x = yield from numbers()
    return x


def g() -> Generator[str, str, None]:
    yield from numbers()
    yield from [1]
    yield 5
    return 5


def h() -> Iterator[int]:
    x = yield 1
    print(x)
    return 5


def i(it: Iterator[int]) -> None:
    it.send(1)
    it.close()
    it.throw(ValueError())


made = h()
made.send(None)
made.close()
made.missing()
