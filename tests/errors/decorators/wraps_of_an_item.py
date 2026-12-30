"""`functools.wraps` with something else than a name."""

from collections.abc import Callable
from functools import wraps

functions: list[Callable[[int], int]] = [abs]


def tell(function: Callable[[int], int]) -> Callable[[int], int]:
    @wraps(functions[0])
    def wrapper(x: int) -> int:
        return function(x)

    print(wrapper.__doc__, wrapper.__module__)
    return wrapper


@tell
def same(x: int) -> int:
    return x
