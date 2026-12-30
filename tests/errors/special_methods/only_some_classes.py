"""A special method that only some of the classes have, or that answers for other classes."""

import copy


class Base:
    pass


class Ordered(Base):
    def __lt__(self, other: Ordered) -> bool:
        return True


class Copied(Base):
    def __copy__(self) -> Base:
        return self

    def __deepcopy__(self, memo: dict[int, object]) -> Base:
        return self


def f(items: list[Base], one: Base, other: Ordered | Copied) -> None:
    print(sorted(items))
    print(one < one, other < other)
    print(copy.copy(one), copy.deepcopy(items), copy.copy(other))
