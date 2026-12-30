"""An exception without a group gets one that comes from the `except*`."""


def alone() -> None:
    try:
        raise ValueError(7)
    except* ValueError as group:
        print(repr(group))
        raise


alone()
