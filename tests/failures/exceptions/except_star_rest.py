"""What `except*` doesn't handle goes on with its own traceback."""


def body() -> None:
    raise ExceptionGroup("all", [ValueError(1), ExceptionGroup("inner", [TypeError(2), ValueError(3)])])


def rest() -> None:
    try:
        body()
    except* TypeError as group:
        print("handled", group)


rest()
