"""Bases that know nothing of each other."""
import sys


class Named:
    def __init__(self, name: str) -> None:
        self.name = name

    def label(self) -> str:
        return f"<{self.name}>"


class Counted:
    def __init__(self) -> None:
        self.count = 0
        self.log: list[str] = []

    def add(self, text: str) -> None:
        self.count += 1
        self.log.append(text)


class Both(Named, Counted):
    def __init__(self, name: str) -> None:
        Named.__init__(self, name)
        Counted.__init__(self)
        self.extra = len(name)

    def report(self) -> str:
        return f"{self.label()} {self.count} {self.log} {self.extra}"


def touch(c: Counted, text: str) -> int:
    c.add(text)
    c.count += 10
    return c.count


def rename(n: Named, name: str) -> str:
    n.name = name
    return n.label()


both = Both("x" * len(sys.argv))
both.add("one")
print(touch(both, "two"), rename(both, "new"), both.report())
plain = Counted()
print(touch(plain, "x"), plain.log)
named = Named("n")
print(rename(named, "other"), named.name)
things: list[Named] = [named, both]
for thing in things:
    print(thing.name, thing.label(), isinstance(thing, Counted), type(thing).__name__)
    if isinstance(thing, Counted):
        thing.add(thing.name)
        print(thing.count, thing.log)
