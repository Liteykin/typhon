"""Calls of `property` with the wrong parts."""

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

    a = property()
    b = property(doc="x")
    c = property(_nope)
    d = property(limit)
    e = property(_get, _set, None, "doc", 5)
    f = property(_get, setter=_set)
    g = property(two)
    h = property(other)
    i = property(_get, _odd)
    j = property(_get, lambda self, v: None)
    k = property(lambda self, v: 1)
    l = property(_static)
    m = property(module_get)
    n = cached_property(module_get)
    o = cached_property(_get)
    p = property(_get, module_get)
    q = property(_get).setter(_set)
    r = cached_property(lambda self: self._get() * 2)


class Again:
    module_get = other
    x = property(module_get)
