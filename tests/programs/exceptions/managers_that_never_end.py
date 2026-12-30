"""`with` around code that always raises, and managers that do so themselves."""

from types import TracebackType
from typing import Never


def stop(text: str) -> Never:
    raise ValueError(text)


class M:
    def __init__(self, quiet: bool) -> None:
        self.quiet = quiet

    def __enter__(self) -> "M":
        print("in")
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> bool:
        print("out", error)
        return self.quiet


class Bad:
    def __enter__(self) -> Never:
        raise KeyError("enter")

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> None:
        print("never")


class Late:
    def __enter__(self) -> int:
        return 5

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> Never:
        raise OSError("exit")


def f() -> int:
    with M(True):
        stop("a")
    return 3


def g() -> int:
    with M(False) as m, Late() as l:
        print(m.quiet, l)
        return 5
    return 8


def h() -> int:
    with Bad():
        return 6
    return 7


for c in [f, g, h]:
    try:
        print(c())
    except (KeyError, OSError) as e:
        print(type(e), e)
