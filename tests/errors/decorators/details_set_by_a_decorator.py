"""`__doc__` of a function that is calculated from the function itself."""

from collections.abc import Callable


def tell(function: Callable[[int], int]) -> Callable[[int], int]:
    def wrapper(x: int) -> int:
        return function(x)

    wrapper.__doc__ = wrapper.__name__ + "a"
    return wrapper


@tell
def same(x: int) -> int:
    return x


print(same(1), same.__doc__)
