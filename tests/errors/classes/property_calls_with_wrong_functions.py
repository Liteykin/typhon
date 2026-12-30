"""Functions that can't do what a property needs."""

from functools import cached_property


def module_get(a: "A") -> int:
    return 1


def two(a: "A", b: int) -> int:
    return b


def other(b: str) -> int:
    return 1


class A:
    limit = 5

    def _get(self) -> int:
        return 1

    def _set(self, value: int) -> None:
        pass

    def _odd(self) -> int:
        return 5

    @staticmethod
    def _static() -> int:
        return 1

    g = property(two)
    h = property(other)
    i = property(_get, _odd)
    m = property(module_get)
    n = cached_property(module_get)
    o = cached_property(_get)
    p = property(_get, module_get)

