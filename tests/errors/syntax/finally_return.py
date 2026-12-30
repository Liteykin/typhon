"""`return` in a `finally`."""


def f() -> int:
    try:
        return 1
    finally:
        return 2
