"""`object.__dict__[name]` and its methods only look at the object itself."""

import sys
from typing import Any


class A:
    level = 3

    def __init__(self, x: int) -> None:
        self.x = x
        self.__dict__["y"] = x + 1
        self.__dict__["size"] = 40

    @property
    def size(self) -> int:
        return self.__dict__["size"] + 2

    def find(self, name: str) -> Any:
        return self.__dict__[name]

    def store(self, name: str, value: Any) -> None:
        self.__dict__[name] = value


a = A(len(sys.argv))
print(a.x, a.y, a.size, a.find("x"), a.find("size"))
for name in ["x", "y", "z", "level", "find"]:
    try:
        print(a.find(name))
    except KeyError as error:
        print("KeyError", error)
a.store("z", 2.5)
a.store("x", 70)
a.store("level", 9)
print(a.x, a.z, a.level, A.level, a.find("level"), a.__dict__)
print("x" in a.__dict__, "w" not in a.__dict__, "level" in A(1).__dict__)
word = "x" * len(sys.argv)
print(word in a.__dict__, word + "z" in a.__dict__)
print(a.__dict__.get(word), a.__dict__.get("none"), a.__dict__.get("none", 5))
del a.__dict__[word]
print(hasattr(a, "x"))
try:
    del a.__dict__[word]
except KeyError as error:
    print("KeyError", error)
print(a.__dict__.pop("z"), a.__dict__.pop("z", None), a.__dict__.setdefault("q", 6), a.__dict__.setdefault("q", 7))
a.__dict__.update({"x": 1, "r": 2})
print(a.x, a.r, a.__dict__)
b = A(5)
b.__dict__.update(a.__dict__)
print(b.__dict__, b.x)
b.__dict__.clear()
print(b.__dict__, b.level, hasattr(b, "x"))
print(vars(a)["x"], vars(a)[word])


class Bunch:
    def __init__(self, **values: int) -> None:
        self.__dict__.update(values)


bunch = Bunch(one=1, two=2)
print(bunch.one + bunch.two, bunch.__dict__)
