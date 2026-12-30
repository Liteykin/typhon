"""`__doc__` and `__module__` where only the running program could tell."""

import operator
from collections.abc import Callable


class Any:
    """A class that answers itself."""

    def __getattribute__(self, name: str) -> object:
        return 1


def show(f: Callable[[int], int], xs: list[int]) -> None:
    print(f.__doc__, f.__module__, xs.__doc__, xs.__module__)


print(Any().__doc__)
print(len.__doc__, operator.add.__name__)
