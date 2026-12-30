"""What an object of `functools.cache` and `lru_cache` says about itself, which is what its function says."""

import functools
import sys
from collections.abc import Callable


class Add:
    """Adds."""

    def __init__(self, n: int) -> None:
        self.n = n

    def __call__(self, a: int) -> int:
        return a + self.n


class Shape:
    @functools.cache
    def size(self) -> int:
        """How big it is."""
        return 3


@functools.cache
def double(n: int) -> int:
    """Doubles."""
    return n * 2


@functools.lru_cache(maxsize=2)
def triple(n: int) -> int:
    return n * 3


def added(a: int, b: int) -> int:
    return a + b


def timed(f: Callable[[int], int]) -> Callable[[int], int]:
    @functools.wraps(f)
    def inner(n: int) -> int:
        return f(n)

    return inner


print(double.__name__, double.__qualname__, double.__doc__, double.__module__, triple.__name__, triple.__doc__)
print(double.__wrapped__(3), double.__wrapped__.__name__, Shape.size.__name__, Shape.size.__doc__, Shape().size())
print(type(double).__name__, type(double).__module__, type(double.cache_info()).__name__, double.cache_info())
print(timed(double).__name__, timed(triple).__doc__, timed(double).__doc__, timed(triple).__qualname__)
print(getattr(double, "__name__"), getattr(triple, "__name__", "nothing"), hasattr(double, "__qualname__"))
print([hasattr(double, name) for name in ["__name__", "cache_info", "__code__", sys.argv[0]]])

# An object has no name that they could take over.
objects = [functools.cache(Add(5)), functools.cache(functools.partial(added, 5))]
for cached in objects:
    print(cached(len(sys.argv)), cached.__module__, getattr(cached, "__name__", "nothing"), hasattr(cached, "__name__"))
    try:
        print(cached.__qualname__)
    except AttributeError as error:
        print(error)
print(objects[0].__doc__, type(functools.partial(added, 1)).__name__, functools.cache(double)(4))
try:
    print(getattr(double, "size" if len(sys.argv) < 5 else "cache_info"))
except AttributeError as error:
    print(error)
