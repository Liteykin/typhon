"""Exceptions with a number of an error, and those with the place of a wrong letter."""


class OwnError(UnicodeDecodeError):
    pass


def f(x: int | str) -> None:
    raise FileNotFoundError(2, 5)


raise OwnError("utf-8", b"a", 0, 1, "no")
