"""What a function knows about itself, whether it is called by its name or is a value."""

import asyncio
import functools
import math
import sys
from collections.abc import Callable, Iterator
from typing import overload


def plain(n: int) -> int:
    """Gives it back.

    That is all.
    """
    return n


def bare(n: int) -> int:
    return n


def generic[T](x: T) -> T:
    """Works for all."""
    return x


def counting(n: int) -> Iterator[int]:
    """Counts."""
    yield from range(n)


async def waiting(n: int) -> int:
    """Waits."""
    await asyncio.sleep(0)
    return n


@overload
def several(x: int) -> int: ...
@overload
def several(x: str) -> str: ...


def several(x):
    """Takes both."""
    return x


def outer(size: int) -> Callable[[int], int]:
    def inner(n: int) -> int:
        """Adds."""
        return n + size

    print(inner.__name__, inner.__qualname__, inner.__doc__, inner.__module__)
    return inner


def usage() -> str:
    f"no text of {len(sys.argv)}"
    return f"{usage.__name__}: {usage.__doc__}"


class Animal:
    def speak(self, n: int) -> int:
        """Says something."""
        return n

    @staticmethod
    def helper(n: int) -> int:
        """Helps."""
        return n

    @classmethod
    def make(cls, n: int) -> str:
        """Makes one."""
        return cls.make.__qualname__ + cls.speak.__name__ * n

    @property
    def size(self) -> int:
        """How big it is."""
        return 3

    def __hidden(self) -> int:
        return 1

    def names(self) -> str:
        return f"{self.__hidden.__name__} {self.__hidden.__qualname__} {self.names.__name__}"

    class Leg:
        def walk(self) -> None:
            "Goes."


class Dog(Animal):
    def speak(self, n: int) -> int:
        return n * 2


class Caller:
    """Can be called."""

    def __call__(self, n: int) -> int:
        return n + 100


print(plain.__name__, plain.__qualname__, plain.__module__, repr(plain.__doc__), plain(1))
print(bare.__name__, bare.__doc__, len(plain.__doc__.split()))
print(generic.__name__, generic.__doc__, counting.__qualname__, counting.__doc__)
print(waiting.__name__, waiting.__doc__, several.__name__, several.__doc__, usage())
print(Animal.speak.__qualname__, Animal.helper.__doc__, Dog.helper.__qualname__, Animal.size.__doc__)
print(Animal.Leg.walk.__qualname__, Animal.Leg().walk.__doc__, Animal().names(), Dog.make(len(sys.argv)))
print(len.__name__, len.__qualname__, len.__module__, print.__name__, math.sqrt.__name__)
print("a".upper.__name__, "a".upper.__qualname__, [1].append.__qualname__, str.upper.__name__)

animals = [Animal(), Dog()]
for animal in animals:
    print(animal.speak.__qualname__, animal.speak.__doc__, animal.helper.__qualname__)

functions: list[Callable[[int], int]] = [plain, bare, outer(3), lambda n: n, abs, animals[1].speak, Animal.helper]
for f in functions:
    print(f.__name__, f.__qualname__, f.__module__, f(-2))
for f in functions[:4] + functions[5:]:
    text = f.__doc__
    print("nothing" if text is None else text.split()[0])
makers: list[Callable[[], Animal]] = [Animal, Dog]
print([(make.__name__, make.__qualname__, make.__doc__) for make in makers])


def added(a: int, b: int) -> int:
    return a + b


def name_of(f: Callable[[int], int]) -> str:
    return getattr(f, "__name__", "an object")


for f in [*functions, Caller(), functools.partial(added, 3)]:
    print(name_of(f), hasattr(f, "__qualname__"))
    try:
        print(f.__qualname__)
    except AttributeError as error:
        print("no name:", error)
print(getattr(plain, "__doc__") == plain.__doc__, getattr(Animal, "__name__"), hasattr(Animal, "__qualname__"))
print(getattr(animals[0], "__name__", None), getattr(Animal, "__name__", None), hasattr(animals[0], "__doc__"))
print(getattr(animals[1], "__class__"), getattr(animals[1], "__module__"), hasattr(3, "__name__"))


@functools.lru_cache(maxsize=8)
def kept(n: int) -> int:
    """Keeps it."""
    return n


print(kept(1), kept.__name__, kept.__qualname__, kept.__doc__, kept.__module__)
