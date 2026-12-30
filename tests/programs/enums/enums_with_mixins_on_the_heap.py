"""Members of an enum below a class with methods are the same wherever they are."""
from enum import Enum
from abc import ABC, abstractmethod


class Shown:
    prefix = ">"

    def show(self) -> str:
        return self.prefix + str(self)


class Loud(Shown):
    def show(self) -> str:
        return super().show().upper()


class Fruit(Loud, Shown, Enum):
    APPLE = 1
    PEAR = 2.5

    @property
    def half(self) -> float:
        return self.value / 2


print(Fruit.APPLE.show(), Fruit.PEAR.half, {Fruit.APPLE: 1}, {f: f.show() for f in Fruit}, Fruit.APPLE.prefix)
x: Fruit | None = Fruit.PEAR
print(x is Fruit.PEAR, x is None, x == Fruit.APPLE, [Fruit.PEAR] == [x], x in (Fruit.APPLE, Fruit.PEAR), hash(x) == hash(Fruit.PEAR))
