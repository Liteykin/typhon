"""What nobody can ask a class, an object or a function about itself, or set there."""

from collections.abc import Callable


class Animal:
    """An animal."""

    def speak(self) -> None:
        pass


def plain(n: int) -> int:
    return n


def wrap(f: Callable[[int], int]) -> Callable[[int], int]:
    def inner(n: int) -> int:
        return f(n)

    print("made")
    inner.__name__ = f.__name__
    return inner


def count(f: Callable[[int], int]) -> Callable[[int], int]:
    def inner(n: int) -> int:
        return f(n)

    inner.__name__ = 5
    return inner


animal = Animal()
print(animal.__name__, animal.__qualname__, (3).__name__)
print(Animal.__mro__, Animal.__bases__, Animal.__init__)
print(plain.__code__, plain.__defaults__, plain.__nme__, wrap(plain).__dok__)
print("a".__hash__)
Animal.__doc__ = "Another one."
Animal.__name__ = "Other"
print(__class__)
