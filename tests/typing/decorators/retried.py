"""Decorators with and without arguments, on the same function."""

import functools
import time


def timed(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        print("start", func.__name__)
        result = func(*args, **kwargs)
        print("stop")
        return result

    return wrapper


def retry(times):
    def decorator(func):
        def wrapper(*args, **kwargs):
            for _ in range(times - 1):
                try:
                    return func(*args, **kwargs)
                except ValueError:
                    pass
            return func(*args, **kwargs)

        return wrapper

    return decorator


@timed
def add(a, b=2):
    return a + b


@retry(3)
def shout(text):
    return text.upper()


print(add(1), add(3, b=4), shout("x"))
