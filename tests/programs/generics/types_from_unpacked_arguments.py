"""What a type parameter is for `**words`, and for a class in a list of classes."""


class Animal: ...


class Dog(Animal): ...


def values[T](**more: T) -> list[T]:
    return list(more.values())


def made[T](kinds: list[type[T]]) -> list[T]:
    return [kind() for kind in kinds]


words = {"a": 1, "b": 2}
print(values(**words), values(a=1), values(a="x", **{"b": "y"}))
print(len(made([Animal, Dog])), [type(animal).__name__ for animal in made([Dog])])
