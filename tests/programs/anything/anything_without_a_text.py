"""The text of an object without `__str__` and `__repr__` has its class and its address."""

from typing import Any


class A:
    def __init__(self) -> None:
        self.x = 1


class P:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"P{self.n}"


def only_class(x: Any) -> str:
    text = str(x)
    at = text.find("0x")
    if at < 0:
        return text
    end = text.index(">", at)
    return text[:at] + ("hex" if int(text[at + 2 : end], 16) > 0 else "") + text[end:]


xs: list[Any] = [A(), P(3), 5]
a = xs[0]
print(only_class(a), only_class(xs), only_class(P(1)), only_class(5))
print(str(a) == str(a), f"{a}" == repr(a), str(xs[0]) == str(a))
