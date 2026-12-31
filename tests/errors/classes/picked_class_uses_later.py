"""The arguments of a class that was picked still can't use what comes later."""
from collections.abc import Callable


class Wants:
    def __init__(self, give: Callable[[], object]) -> None:
        self.value = give()


def with_function(cls: type[Wants]) -> Wants:
    return cls(lambda: later())


def with_class(cls: type[Wants]) -> Wants:
    return cls(lambda: Late().name)


print(with_function(Wants).value)
print(with_class(Wants).value)


def later() -> int:
    return 5


class Late:
    name = "x"
