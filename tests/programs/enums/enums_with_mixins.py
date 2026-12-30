"""Enums with a second base."""
import sys
from enum import Enum, IntEnum, StrEnum, auto


class Color(str, Enum):
    RED = "red"
    GREEN = "green"

    def loud(self) -> str:
        return self.upper() + "!"


class Level(int, Enum):
    LOW = 1
    HIGH = 5


class Labelled:
    def label(self) -> str:
        return f"<{type(self).__name__}>"

    def shown(self) -> str:
        return self.label().lower()


class Fruit(Labelled, Enum):
    APPLE = 1
    PEAR = 2

    def label(self) -> str:
        return super().label() + self.name


class Animal(Labelled, StrEnum):
    CAT = auto()
    DOG = auto()


print(Color.RED, repr(Color.RED), Color.RED == "red", Color("green"), Color.RED.value, Color.GREEN.loud())
print(f"{Color.RED}", "%s" % Color.RED, Color.RED + "x", len(Color.RED), sorted(Color))
print(Level.LOW, repr(Level.LOW), Level.LOW < Level.HIGH, Level.LOW + 1, Level(5).name, f"{Level.HIGH}")
print(Fruit.APPLE, Fruit.PEAR.label(), Fruit.PEAR.shown(), isinstance(Fruit.APPLE, Labelled), list(Fruit))
print(Animal.CAT, Animal.DOG.label(), Animal.DOG.shown(), Animal.CAT + "s")
print(isinstance(Color.RED, str), isinstance(Level.LOW, int), issubclass(Fruit, Labelled))


class Ordered:
    def rank(self) -> int:
        raise NotImplementedError

    def __lt__(self, other: "Ordered") -> bool:
        return self.rank() < other.rank()


class Counted:
    seen: list[str] = []

    @classmethod
    def note(cls) -> int:
        cls.seen.append(cls.__name__)
        return len(cls.seen)


class Size(Ordered, Counted, Enum):
    BIG = "b"
    SMALL = "s"

    def rank(self) -> int:
        return 1 if self is Size.SMALL else 2


class Speed(Ordered, Enum):
    FAST = 10
    SLOW = 1

    def rank(self) -> int:
        return self.value


print(sorted(Size), max(Size), Size.BIG < Size.SMALL, Size.note(), Size.seen, min(Speed))
mixed: list[Ordered] = [Size.BIG, Speed.FAST, Size.SMALL, Speed.SLOW]
print(sorted(mixed), [type(x).__name__ for x in mixed], Size.BIG in mixed, mixed.index(Speed.SLOW))
for x in mixed:
    match x:
        case Size.BIG:
            print("big")
        case Speed():
            print("speed", x.name, x.value)
        case _:
            print("other", x)
table: dict[Ordered, int] = {Size.BIG: len(sys.argv), Speed.FAST: 2}
print(table[Size.BIG], table.get(Speed.SLOW), table)


def label(x: Labelled) -> str:
    return x.label()


print(label(Fruit.PEAR), label(Animal.CAT), Fruit(2).shown(), Fruit["APPLE"].label())
