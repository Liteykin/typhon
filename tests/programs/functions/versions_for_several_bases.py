"""`functools.singledispatch` for objects whose classes have several bases."""

from functools import singledispatch


class Animal: ...


class Bird(Animal): ...


class Fish(Animal): ...


class FlyingFish(Bird, Fish): ...


class Stone: ...


class Fossil(Stone, Animal): ...


@singledispatch
def describe(thing: object) -> str:
    return "something"


@describe.register
def _(thing: Animal) -> str:
    return "an animal"


@describe.register
def _(thing: FlyingFish) -> str:
    return "a fish that flies"


@describe.register
def _(thing: Fossil) -> str:
    return "a fossil"


print(describe(FlyingFish()), describe(Bird()), describe(Fish()), sep=", ")
print(describe(Fossil()), describe(Stone()), describe(1), sep=", ")
