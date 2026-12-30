"""What `__dict__` and `dir` show of a `cached_property`."""

import sys
from abc import ABC, abstractmethod
from functools import cached_property


class Slim:
    __slots__ = ("n", "__dict__")

    def __init__(self) -> None:
        self.n = len(sys.argv)

    @cached_property
    def area(self) -> int:
        print("computed")
        return self.n


s = Slim()
print(s.area, s.area, s.__dict__)


class Step(ABC):
    @property
    @abstractmethod
    def cost(self) -> float: ...

    @property
    def twice(self) -> float:
        return self.cost * 2


class Slow(Step):
    @cached_property
    def cost(self) -> float:
        print("slow")
        return 2.5


class Plain(Step):
    cost = property(lambda self: 1.0)


for step in [Slow(), Plain(), Slow()]:
    print(step.twice, step.cost)


class Base:
    @property
    def name(self) -> str:
        return "base"


class Kept(Base):
    @cached_property
    def name(self) -> str:
        return super().name + "!"


print(Kept().name, Base().name)


class Fails:
    def __init__(self) -> None:
        self.tries = 0

    @cached_property
    def value(self) -> int:
        self.tries += 1
        if self.tries < 3:
            raise ValueError(f"try {self.tries}")
        return self.tries


f = Fails()
while True:
    try:
        print(f.value)
        break
    except ValueError as problem:
        print(problem)
print(f.value, f.__dict__["value"], "value" in f.__dict__, f.__dict__.get("nope"))
f.__dict__["value"] = 8
print(f.value)
f.__dict__.pop("value")
print(f.value)
f.value = 5
print(dir(f)[-2:], "value" in dir(Fails()))
