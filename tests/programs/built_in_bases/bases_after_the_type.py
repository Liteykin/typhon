"""Methods of a base after a built-in type, where the type has none of its own and Python calls them."""

from collections import OrderedDict
from collections.abc import Iterator


class Told:
    def __str__(self) -> str:
        return f"{type(self).__name__} as a text"

    def __call__(self) -> str:
        return "called"


class Backwards:
    def __reversed__(self) -> Iterator[int]:
        return iter([3, 2])


class Settings(dict[str, int], Told):
    pass


class Ordered(OrderedDict[str, int], Told):
    pass


class Items(list[int], Told):
    pass


class Members(set[int], Told):
    pass


class Fixed(frozenset[int], Told):
    pass


class Whole(int, Told):
    pass


class Broken(float, Told):
    pass


class Pair(tuple[int, ...], Told):
    pass


class Word(str, Backwards):
    pass


def show(value: Told) -> None:
    print(value, str(value), f"{value}", repr(value), value())


settings, whole = Settings(a=1), Whole(3)
print(settings, f"{settings}", settings["a"], len(settings))
print(whole, whole + 1, str(whole), repr(whole))
for value in [settings, Ordered(a=1), Items([1, 2]), Members([1]), Fixed([1]), whole, Broken(2.5), Pair([1, 2])]:
    show(value)
print(list(reversed(Word("ab"))), Word("ab"))
