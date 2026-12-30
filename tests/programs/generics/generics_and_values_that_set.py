"""A block stays whole when the one below it goes away, wherever its last statement sets variables."""

from collections.abc import Callable


def same[T](x: T) -> T:
    y: int | str = min(-1, 0)
    if isinstance(y, int):
        print(1 if (a := y) else (a := y), a)
    elif isinstance(y, str):
        pass
    return x


def called[T](x: T) -> int:
    if isinstance(x, int):
        print((lambda n: n + 1)(4), "one", x)
    elif isinstance(x, str):
        print((lambda s: s + "!")(x), "two", x)
    else:
        print([b := 1, (lambda: b)(), b + 1])
    return 5


def last[T](x: T) -> T:
    if isinstance(x, int):

        def shown(n: int, word: str = "none") -> None:
            pass

        shown(1)
    else:
        print("other", (c := 3) + c, (lambda n: n + n)(2), c)
    return x


print(same(1.5))
print(called(1), called("a"), called(2.5))
print(last(1), last("b"))


class Holder:
    def __init__(self, f: Callable[[int], int], start: int) -> None:
        self.value = f(start)


def functions[T](x: T, n: int) -> int:
    f: Callable[[int], int] = abs if isinstance(x, int) else (lambda n: n * 2)
    if isinstance(x, int):
        return f(n)
    elif isinstance(x, str) and Holder(lambda n: n + len(x), n).value > 3:
        return Holder(abs, n).value
    return f(n) + 100


print(functions(1, -7), functions("abc", -2), functions("abcdefg", -2), functions(2.5, -9))
