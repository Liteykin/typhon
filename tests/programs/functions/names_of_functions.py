"""What a function says about itself can come from another one."""

from collections.abc import Callable
from functools import wraps


class Shop:
    def open(self) -> int:
        """Opens the shop."""
        return 1


def like_the_shop[**P, R](function: Callable[P, R]) -> Callable[P, R]:
    @wraps(function)
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return function(*args, **kwargs)

    inner.__doc__ = Shop.open.__doc__
    return inner


@like_the_shop
def start() -> int:
    """Starts."""
    return 2


print(start(), start.__name__, start.__doc__)
