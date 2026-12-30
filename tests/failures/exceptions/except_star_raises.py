"""New exceptions from several `except*` end up in one group, next to what is left."""


def body() -> None:
    try:
        raise LookupError("first")
    except LookupError:
        raise ExceptionGroup("all", [ValueError(1), TypeError(2), OSError(3), EOFError(4)])


def new() -> None:
    try:
        body()
    except* ValueError as group:
        raise KeyError(5) from group
    except* TypeError as group:
        raise group
    except* OSError:
        raise


new()
