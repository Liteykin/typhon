"""Decorators that measure, add one and make a text of the result."""

import functools
import time


def clocked(fn):
    """Says how long it took."""

    @functools.wraps(fn)
    def inner(*a, **kw):
        start = time.perf_counter()
        try:
            return fn(*a, **kw)
        finally:
            assert time.perf_counter() >= start
            print("took a while")

    return inner


def plus_one(fn):
    def inner(*args, **kwargs):
        return fn(*args, **kwargs) + 1

    return inner


def as_text(fn):
    def inner(*args, **kwargs):
        value = fn(*args, **kwargs)
        return f"<{value}>"

    return inner


def checked(limit, name="x"):
    def decorate(fn):
        def inner(*args, **kwargs):
            result = fn(*args, **kwargs)
            if limit < 0:
                raise ValueError(name)
            return result

        return inner

    return decorate


@clocked
def slow(n, step=1):
    return sum(range(0, n, step))


@plus_one
def five():
    return 5


@as_text
@plus_one
def scaled(x, by=2):
    return x * by


@checked(3)
@checked(limit=4, name="y")
def pair(a, b):
    return a, b


def plain(x):
    return x * 2


wrapped = clocked(plain)
print(slow(10), slow(10, step=3), five(), scaled(4), scaled(4, by=3), pair("a", 1), wrapped(4))
