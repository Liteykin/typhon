"""Versions for `None`, for bases, with `*rest` and `**others`, and a version that takes another one's place."""

from functools import singledispatch


class Animal:
    pass


class Dog(Animal):
    pass


class Puppy(Dog):
    pass


@singledispatch
def show(value: object, *rest: int, **others: str) -> str:
    return f"object {rest} {others}"


@show.register(type(None))
def nothing(value: object, *rest: int, **others: str) -> str:
    return f"nothing at all {rest} {others}"


@show.register
def _(value: Puppy, *rest: int, **others: str) -> str:
    return f"puppy {rest} {others}"


@show.register
def _(value: Animal, *rest: int, **others: str) -> str:
    return f"animal {rest} {others}"


@show.register
def _(value: Dog, *rest: int, **others: str) -> str:
    return f"dog {rest} {others}"


@show.register
def _(value: str, *rest: int, **others: str) -> str:
    return f"text {value} {rest} {others}"


everything: list[object] = [None, Animal(), Dog(), Puppy(), 1.5, "a"]
for one in everything:
    print(show(one), show(one, 1, 2, word="b"))
