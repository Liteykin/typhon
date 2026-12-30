"""Flags on the heap, in files, pickled and copied."""
import copy
import json
import sys
from enum import Flag, IntFlag, auto

class Base:
    def tell(self) -> str:
        return "base"

class A(Base, Flag):
    X = auto()
    Y = auto()
    XY = X | Y
    def tell(self) -> str:
        return f"A{self.value}"

class N(Base, IntFlag):
    X = 1
    Y = 2
    def tell(self) -> str:
        return f"N{self.value}"

class Plain(Base):
    pass

all: list[Base] = [Plain(), A.X, A.X | A.Y, N.X, N.X | N.Y | 8]
for one in all:
    print(one.tell(), isinstance(one, A), isinstance(one, N))
a = A(len(sys.argv)) | A.Y
print(a is A.XY, a == A.XY, a, repr(N.X | 2), (N.X | N.Y) is N(3), N.Y | len(sys.argv) == 3)
print(copy.copy(a) is a, copy.deepcopy([a])[0] == a, json.dumps({"a": a.value, "b": (N.X | N.Y).value}))
seen = {A.X: 1, A.XY: 2}
print(seen[a], a in seen, {A.X | A.Y, A.XY})
