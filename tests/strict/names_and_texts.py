"""`__name__` of a value that might be an object with a `__call__`, which has none."""

from collections.abc import Callable


class Caller:
    """Can be called."""

    def __call__(self, n: int) -> int:
        return n


def plain(n: int) -> int:
    """Gives it back."""
    return n


def shown(f: Callable[[int], int]) -> str:
    return f"{f.__name__} {f.__qualname__} {f.__module__}"


def asked(f: Callable[[int], int]) -> str:
    return getattr(f, "__name__", "an object") if hasattr(f, "__name__") else "nothing"


def safe(caller: Caller) -> str:
    return f"{type(caller).__name__} {caller.__doc__} {caller.__class__.__qualname__} {caller.__module__}"


print(shown(plain), shown(Caller()), asked(plain), asked(Caller()), safe(Caller()))
print(plain.__name__, plain.__doc__)
