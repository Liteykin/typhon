"""`Whole = int` and `Animal = Dog`: second names for types."""


class Dog:
    def __init__(self, name: str) -> None:
        self.name = name


Whole = int
Animal = Dog
Text = str


def f(x: Whole, dog: Animal) -> Whole:
    return x + len(dog.name)


print(f(3, Dog("Rex")), Text(5) + "!")
