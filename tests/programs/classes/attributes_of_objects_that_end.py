"""Objects that end while attributes come and go by their names."""

import sys
from typing import Any


class Part:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("end of", self.name)


class Holder:
    kind = "holder"

    def __init__(self) -> None:
        self.first = Part("first")
        self.second = Part("second")

    def drop(self) -> None:
        del self.first
        print("dropped")


class Open:
    def __init__(self, **values: Part) -> None:
        for name, value in values.items():
            setattr(self, name, value)


class Hooked:
    def __init__(self) -> None:
        self.part = Part("hooked")

    def __setattr__(self, name: str, value: Any) -> None:
        print("set", name)
        super().__setattr__(name, value)

    def __delattr__(self, name: str) -> None:
        print("del", name)
        super().__delattr__(name)


class Made:
    def __getattr__(self, name: str) -> Part:
        return Part(name)


def test(word: str) -> None:
    holder = Holder()
    holder.drop()
    holder.first = Part("again")
    holder.first = Part("third")
    setattr(holder, word, Part("fourth"))
    print("set by name")
    delattr(holder, word)
    print("deleted by name")
    many = Open(a=Part("a"), b=Part("b"))
    setattr(many, "a", Part("new a"))
    print("replaced")
    delattr(many, "b")
    print("deleted")
    many.__dict__["c"] = Part("c")
    many.__dict__.pop("c")
    print("popped")
    hooked = Hooked()
    hooked.part = Part("other")
    print("changed")
    del hooked.part
    print("gone")
    print(Made().x.name)
    print(getattr(Made(), "y").name)
    print("end")


test("first" if len(sys.argv) < 9 else "second")
print("over")
