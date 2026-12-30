"""A `ClassVar` without a value, which a class below it or a later statement sets."""

from typing import ClassVar


class Plugin:
    name: ClassVar[str]
    count: ClassVar[int] = 0
    first: ClassVar["Plugin"]

    def show(self) -> str:
        Plugin.count += 1
        return f"plugin {self.name}"


class A(Plugin):
    name = "a"


class B(Plugin):
    name = "b"


Plugin.first = A()
print(Plugin.first.show(), B().show(), A.name, B.name, Plugin.count)
for p in [A(), B()]:
    print(p.show(), p.name)


class Unit:
    zero: ClassVar["Unit"]

    def __init__(self, x: int) -> None:
        self.x = x


Unit.zero = Unit(0)


def f() -> int:
    return Unit.zero.x


print(f(), Unit.zero is Unit.zero, Unit(1).zero.x)
