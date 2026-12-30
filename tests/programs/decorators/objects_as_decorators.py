"""Objects and their methods as decorators, which keep the names and defaults of a function."""

from typing import Callable


class D:
    def __init__(self, name: str) -> None:
        self.name = name

    def __call__[**P, R](self, func: Callable[P, R]) -> Callable[P, R]:
        def inner(*args: P.args, **kwds: P.kwargs) -> R:
            print(self.name)
            return func(*args, **kwds)
        return inner


@D("a")
def f(x: int, y: int = 2) -> int:
    return x + y


print(f(1), f(1, y=4))


class Counts:
    def __init__(self) -> None:
        self.calls = 0

    def counted[**P, R](self, func: Callable[P, R]) -> Callable[P, R]:
        def inner(*args: P.args, **kwds: P.kwargs) -> R:
            self.calls += 1
            return func(*args, **kwds)

        return inner


counts = Counts()


@counts.counted
@D("b")
def g(*parts: str, end: str = "!") -> str:
    return "".join(parts) + end


@counts.counted
def h() -> None:
    print("h")


print(g("a", "b"), g(end="?"), counts.calls)
h()
print(counts.calls, D("c")(f)(5, y=1))
