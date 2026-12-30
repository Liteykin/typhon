"""Built-in functions and special methods in ways that programs rarely use them."""

import sys
from collections.abc import Callable
from typing import Literal, assert_never, cast

n = len(sys.argv)


def said(*asks: Callable[[], object]) -> None:
    for ask in asks:
        try:
            print(ask())
        except (AssertionError, IndexError, RuntimeError, TypeError, ValueError) as error:
            print(f"{type(error).__name__}: {error}")


def kind(word: Literal["yes", "no"]) -> bool:
    if word == "yes":
        return True
    if word == "no":
        return False
    assert_never(word)


def answer(text: str) -> bool:
    return kind(cast(Literal["yes", "no"], text))


print("not reached:")
said(lambda: answer("yes"), lambda: answer("maybe"), lambda: answer("maybe " * 20 * n))


class Shrinks:
    """Gets shorter while somebody goes over it from its end."""

    def __init__(self, size: int) -> None:
        self.items = list(range(size))

    def __len__(self) -> int:
        return len(self.items)

    def __getitem__(self, index: int) -> int:
        found = self.items[index]
        del self.items[max(index - 3, 0):]
        return found


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __add__(self, other: "Money") -> "Money":
        return Money(self.cents + other.cents)

    def __radd__(self, other: int) -> "Money":
        return Money(self.cents + other)

    def __repr__(self) -> str:
        return f"Money({self.cents})"


print("items:")
said(
    lambda: list(reversed(Shrinks(6 * n))), lambda: sum([Money(5), Money(7 * n)]), lambda: b"abc".__contains__(b"bc"),
    lambda: b"abc".__contains__(97), lambda: "abc".__contains__("d"), lambda: (1.5 + 2j).__complex__(), lambda: [1,
    2].__contains__(n),
    lambda: {"a": 1}.__contains__("a"),
)

print("groups:")
group = BaseExceptionGroup("all", [KeyboardInterrupt("stop"), ValueError(n), ExceptionGroup("inner", [TypeError(2), ValueError(3)])])


def is_first(error: BaseException) -> bool:
    return error.args == (n,)


def is_small(error: Exception) -> bool:
    return isinstance(error, ValueError) and error.args[0] < 3


some = ExceptionGroup("some", [ValueError(n), ValueError(5), ExceptionGroup("deep", [ValueError(2), OSError("x")])])
said(
    lambda: group.subgroup(is_first), lambda: group.subgroup(KeyboardInterrupt), lambda: group.subgroup(OSError),
    lambda: [repr(part) for part in group.split(is_first)], lambda: repr(some.subgroup(is_small)),
    lambda: [repr(part) for part in some.split(is_small)], lambda: [repr(part) for part in some.split(OSError)],
    lambda: type(some.subgroup(ValueError)).__name__,
)
