"""Classes with several of the methods, called by name and through their base."""

import sys
from typing import Any


class Both:
    def __init__(self) -> None:
        self.x = 1

    def __getattribute__(self, name: str) -> Any:
        if name == "secret":
            raise AttributeError("it is a secret")
        return super().__getattribute__(name)

    def __getattr__(self, name: str) -> Any:
        return f"<{name}>"


b = Both()
print(b.x, b.secret, b.more)
names = ["x", "secret"]
name = names[len(sys.argv) - 1]
print(getattr(b, name), getattr(b, names[len(sys.argv)]))
print(b.__getattribute__(name), b.__getattr__(name))
try:
    print(b.__getattribute__("secret"))
except AttributeError as error:
    print(error)
try:
    print(object.__getattribute__(b, "more"))
except AttributeError as error:
    print(error)


class First:
    def __setattr__(self, name: str, value: Any) -> None:
        print("first", name)
        super().__setattr__(name, value)


class Second(First):
    def __init__(self) -> None:
        self.n = 1

    def __setattr__(self, name: str, value: Any) -> None:
        print("second", name)
        super().__setattr__(name, value + 1)


s = Second()
print(s.n)
s.n = 10
print(s.n)
setattr(s, "n", 20)
print(s.n)
s.__setattr__("n", 30)
print(s.n)
First.__setattr__(s, "n", 40)
print(s.n)
object.__setattr__(s, "n", 50)
print(s.n)
s.__delattr__("n")
print(hasattr(s, "n"))


def change(it: First | Both, name: str, value: Any) -> None:
    setattr(it, name, value)


change(s, "n", 5)
change(b, "x", 6)
print(s.n, b.x)
