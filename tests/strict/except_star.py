"""Strict mode knows what an `except*` leaves over."""


def risky(n: int) -> int:
    if n < 0:
        raise ValueError("negative")
    if n > 10:
        raise TypeError("too large")
    return n


def handles_all(n: int) -> None:
    try:
        print(risky(n))
    except* ValueError as group:
        print(group)
    except* TypeError as group:
        print(group)


def handles_one(n: int) -> None:
    try:
        print(risky(n))
    except* ValueError as group:
        print(group)


def raises_again(n: int) -> None:
    try:
        print(risky(n))
    except* (ValueError, TypeError):
        raise


def raises_new(n: int) -> None:
    try:
        print(risky(n))
    except* ValueError:
        raise KeyError(n)
    except* TypeError:
        try:
            raise LookupError(n)
        except LookupError:
            print("kept")


def makes_groups() -> None:
    try:
        raise ExceptionGroup("all", [ValueError(1)])
    except* ValueError as group:
        print(group)


handles_all(3)
handles_one(-1)
raises_again(3)
raises_new(3)
makes_groups()
