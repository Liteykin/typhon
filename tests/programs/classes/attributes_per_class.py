"""Attributes that classes share, until something sets them for one class."""

import sys
from typing import ClassVar


class Plugin:
    registry: "ClassVar[dict[str, type[Plugin]]]" = {}
    prefix = "?"
    count: int = 0
    label: str
    parts: list[str] = []

    @classmethod
    def begin(cls, name: str = "", mark: str = "-") -> None:
        cls.registry[name or cls.__name__] = cls
        cls.prefix = mark
        cls.count += 1
        cls.label = name + "!"
        cls.parts += [mark]
        print("new", cls.__name__, cls.prefix, cls.count, cls.label, cls.parts)

    def show(self) -> str:
        return self.prefix + type(self).__name__ + str(self.count)

    def grow(self) -> None:
        type(self).prefix += "x"


class A(Plugin):
    pass


class B(Plugin):
    pass


class C(B):
    @classmethod
    def begin(cls, name: str = "", mark: str = "-") -> None:
        super().begin(name, mark)
        print("C", cls.__name__)


class D(C):
    prefix = "d"


for p in (Plugin(), A(), B(), C(), D()):
    print(p.show(), end=" ")
print()
A.begin()
B.begin("bee", "+")
C.begin("c", "*")
print(Plugin.prefix, A.prefix, B.prefix, C.prefix, D.prefix)
print(Plugin.count, A.count, B.count, C.count, D.count)
print(Plugin.parts, A.parts is Plugin.parts, D.parts)
print(A.label, B.label, D.label, D().label)
for name, kind in Plugin.registry.items():
    print(name, kind.__name__, kind().show(), kind.prefix)
for p in (Plugin(), A(), B(), C(), D()):
    p.grow()
print(Plugin.prefix, A.prefix, B.prefix, C.prefix, D.prefix)
Plugin.count = 100
A.count += 1
print(Plugin.count, A.count, B.count, C.count, D.count)
try:
    print(Plugin.label)
except AttributeError as e:
    print(e)
try:
    print(Plugin().label)
except AttributeError as e:
    print(e)
if len(sys.argv) > 1:
    print(Plugin.label)
