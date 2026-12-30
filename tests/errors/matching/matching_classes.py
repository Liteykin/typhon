"""`case Plain(1)` for a class without `__match_args__`."""


class Plain:
    def __init__(self) -> None:
        self.x = 1


def one(p: Plain) -> None:
    match p:
        case Plain(1):
            print(1)
