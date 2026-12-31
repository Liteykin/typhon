"""What `enum` has apart from its classes: members that are marked, checks, and values in bits."""
import enum
from abc import ABC, abstractclassmethod, abstractproperty, abstractstaticmethod
from abc import get_cache_token, update_abstractmethods
from enum import CONTINUOUS, NAMED_FLAGS, UNIQUE, Enum, EnumCheck, Flag, IntFlag, ReprEnum
from enum import auto, member, nonmember, verify


@enum.unique
class Marked(enum.Enum):
    ONE = member(1)
    TWO = member((2, 3))
    LIMIT = nonmember(5)
    NAMES = enum.nonmember({"one": 1})
    THREE = enum.member("x")

    @enum.property
    def twice(self) -> str:
        return f"{self.name}{self.name}"

    @nonmember
    def least(self) -> int:
        return self.LIMIT


@verify(UNIQUE, CONTINUOUS)
class Day(Enum):
    MO = 1
    TU = auto()
    WE = auto()


@verify(EnumCheck.NAMED_FLAGS, enum.CONTINUOUS)
class Right(Flag):
    R = 4
    W = 2
    X = 1
    ALL = 7


@verify(NAMED_FLAGS)
class Word(Enum):
    A = 3


class Code(int, ReprEnum):
    OK = 200
    LOST = 404


class Unit(str, ReprEnum):
    M = "metre"


class Shape(ABC):
    @abstractproperty
    def area(self) -> int: ...

    @abstractclassmethod
    def make(cls) -> "Shape": ...

    @abstractstaticmethod
    def count() -> int: ...


@update_abstractmethods
class Square(Shape):
    @property
    def area(self) -> int:
        return 4

    @classmethod
    def make(cls) -> Shape:
        return cls()

    @staticmethod
    def count() -> int:
        return 1


print(list(Marked), Marked.LIMIT, Marked.NAMES, Marked.ONE.twice, Marked.THREE.least(), len(Marked))
print(list(Day), list(Right), Right.ALL, Word.A)
print(Code.OK, repr(Code.OK), f"{Code.LOST}", Code.OK + 1, str(Unit.M), repr(Unit.M), f"{Unit.M:>7}")
print([enum.bin(n) for n in (0, 1, 10, -1, -5, -8, ~10)], enum.bin(5, 8), enum.bin(-5, max_bits=8))
print(enum.show_flag_values(13), enum.show_flag_values(Right.ALL), enum.show_flag_values(0))
print(list(EnumCheck), UNIQUE, enum.UNIQUE is EnumCheck.UNIQUE)
print(Square.make().area, Square.count(), get_cache_token() == get_cache_token())
try:
    enum.show_flag_values(-1)
except ValueError as error:
    print(error)
