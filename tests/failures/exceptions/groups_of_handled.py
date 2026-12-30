"""A group with exceptions that also led to it, each of which Python shows with its cause once."""


def f() -> None:
    try:
        int("x")
    except ValueError as e:
        raise ExceptionGroup("first", [e, OSError("k")])


try:
    f()
except ExceptionGroup as e:
    raise ExceptionGroup("outer", [e.exceptions[0], e, KeyError("k")]) from e
