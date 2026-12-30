"""A class with `__getattribute__` would also have to say what `__dict__` and `__class__` are."""

from typing import Any


class A:
    def __init__(self) -> None:
        self.x = 1

    def __getattribute__(self, name: str) -> Any:
        print("get", name)
        return super().__getattribute__(name)


a = A()
print(a.__dict__)
print(a.__dict__["x"])
print(a.__class__)
a.__dict__["x"] = 5
print(vars(a), type(a))
