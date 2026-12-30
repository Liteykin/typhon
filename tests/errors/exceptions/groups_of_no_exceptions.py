"""`except*` with something that is no exception."""


class Plain: ...


def only_classes() -> None:
    try:
        print("a")
    except* 5:
        print("b")


def only_exceptions() -> None:
    try:
        print("a")
    except* Plain:
        print("b")


only_classes()
only_exceptions()
