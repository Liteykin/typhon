"""Mixins whose attributes only others set, and some objects without them."""
import sys


class Named:
    name: str

    def hello(self) -> str:
        return "hello " + self.name


class Tagged:
    def tag(self, text: str) -> None:
        self.text = text

    def shown(self) -> str:
        return self.text


class Both(Named, Tagged):
    def __init__(self, name: str) -> None:
        self.name = name


class Late(Named, Tagged):
    def rename(self, name: str) -> None:
        self.name = name


both = Both("a")
print(both.hello(), hasattr(both, "text"))
both.tag("x")
print(both.shown(), hasattr(both, "text"))
late = Late()
try:
    print(late.hello())
except AttributeError as error:
    print(error)
late.rename("b")
print(late.hello())
alone = Tagged()
if len(sys.argv) > 5:
    alone.tag("y")
try:
    print(alone.shown())
except AttributeError as error:
    print(error)
things: list[Tagged] = [both, late, alone]
for thing in things:
    print(hasattr(thing, "text"), getattr(thing, "text", "-"))
    thing.text = "new"
    del thing.text
    print(hasattr(thing, "text"))
names: list[Named] = [late, both]
for named in names:
    print(named.name)
    del named.name
    try:
        print(named.name)
    except AttributeError as error:
        print(error)
