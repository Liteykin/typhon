"""Only the `__eq__` of what is compared is asked. Another class of the program can stop, print or
count in its own one, and nobody notices.
"""

import sys

n = len(sys.argv)


class Dog:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        assert isinstance(other, Dog), "only dogs"
        return self.name == other.name


class Fish:
    asked = 0

    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        Fish.asked += 1
        print("a fish is asked")
        result = isinstance(other, Fish) and self.name == other.name
        return result

    def __hash__(self) -> int:
        return 1


class Cat:
    pass


tom = Cat()


def cat_or_text(i: int) -> Cat | str:
    return tom if i else "Tom"


def dog_or_cat(i: int) -> Dog | Cat:
    return tom if i else Dog("Rex")


def fish_or_cat(i: int) -> Fish | Cat:
    return tom if i else Fish("Wanda")


for i in range(2):
    print(cat_or_text(i) in [tom], cat_or_text(i) in (tom, "Tim"), [tom].count(tom), cat_or_text(i) in {tom})
    print(cat_or_text(i) == tom, (cat_or_text(i), 1) == (tom, 1), {tom: 1}.get(tom), [cat_or_text(i)] == ["Tom"])
print(Fish.asked, dog_or_cat(1) is tom, fish_or_cat(1) is tom)
print(dog_or_cat(1) in [tom], dog_or_cat(0) == Dog("Rex"), fish_or_cat(0) in [Fish("Wanda")], Fish.asked)
try:
    print(dog_or_cat(0) in [tom])
except AssertionError as error:
    print(error)
