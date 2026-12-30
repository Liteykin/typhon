"""`ExitStack` and `chdir`: whatever was entered is left again in the other order."""

import os, sys
from contextlib import AbstractContextManager, ExitStack, chdir


class Timer:
    def __init__(self, name: str) -> None:
        self.name = name

    def __enter__(self) -> int:
        print("in", self.name)
        return len(self.name)

    def __exit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> None:
        print("out", self.name, repr(value))


class Ends(AbstractContextManager[str]):
    def __enter__(self) -> str:
        return "ends"

    def __exit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> bool:
        print("ends", repr(value))
        return True


def add(x: int, y: int = 2) -> int:
    print("add", x, y)
    return x + y


def use(manager: AbstractContextManager[int]) -> int:
    with manager as n:
        return n
    return 0


with ExitStack() as stack:
    a = stack.enter_context(Timer("ab"))
    b = stack.enter_context(open(sys.argv[0]))
    stack.push(Timer("pushed"))
    f = stack.callback(add, 1)
    stack.callback(add, 1, y=3)
    print(a + 1, b.closed, f(2))
print(b.closed)

with ExitStack() as stack:
    stack.enter_context(Timer("outer"))
    s = stack.enter_context(Ends())
    stack.enter_context(Timer("inner"))
    raise ValueError(s)
print("on")
first = ExitStack()
first.enter_context(Timer("moved"))
second = first.pop_all()
first.close()
print("still there")
second.close()
print(use(Timer("abc")))
here = os.getcwd()
with chdir("/"):
    print(os.getcwd())
print(os.getcwd() == here)
