"""`raise ... from None` hides the exception before it."""


def f() -> None:
    try:
        raise ValueError("one")
    except ValueError as e:
        try:
            raise TypeError("two")
        except TypeError:
            raise KeyError("three") from None


try:
    f()
except KeyError as e:
    raise e
