"""An `except*` that waits for the next value."""

from typing import Generator


def go() -> Generator[int, str, None]:
    try:
        got = yield 1
        print("got", got)
        raise ExceptionGroup("g", [ValueError(1), TypeError("t"), KeyError("k")])
    except* ValueError as e:
        got = yield 2
        print("v", got, e.exceptions)
    except* TypeError as e:
        got = yield 3
        print("t", got, len(e.exceptions))
    finally:
        yield 4
        print("end")


g = go()
print(next(g))
try:
    print(g.send("a"), g.send("b"), g.send("c"))
    next(g)
except ExceptionGroup as e:
    print(repr(e))
