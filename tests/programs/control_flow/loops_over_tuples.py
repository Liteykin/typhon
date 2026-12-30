"""Tuples that are written right in the loop: order of evaluation, bases, optional parts."""


class Animal:
    def __init__(self, name: str) -> None:
        self.name = name

    def sound(self) -> str:
        return "..."


class Dog(Animal):
    def sound(self) -> str:
        return f"{self.name} barks"


class Cat(Animal):
    def sound(self) -> str:
        return f"{self.name} purrs"


def said(text: str) -> str:
    print("made", text)
    return text


def fails(n: int) -> int:
    if n > 1:
        raise ValueError(n)
    return n


for text in (said("a"), said("b")):
    print("got", text)
for animal in (Dog("Rex"), Cat("Tom"), Animal("It")):
    print(animal.sound())
total = 0
for x in range(200):
    for nx, ny in ((x + 1, x), (x - 1, x), (x, x + 1), (x, x - 1)):
        total += nx * 3 - ny
print(total)
rest = (3, 4)
for number in (1, 2, *rest):
    print(number, end=" ")
for number in 5, 6:
    print(number, end=" ")
print()
for inner in ([1], [2, 3]):
    inner.append(4)
    print(inner)
try:
    for number in (fails(1), fails(2), fails(3)):
        print("never", number)
except ValueError as error:
    print("ValueError", error)
print([a + b for a, b in (("a", "b"), ("c", "d"))], sum(n * n for n in (1, 2, 3)))
print(max(len(word) for word in ("one", "three")), list(enumerate(("x", "y"))), list(zip((1, 2), ("p", "q"))))
