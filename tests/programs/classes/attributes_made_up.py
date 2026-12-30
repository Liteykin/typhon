"""`__getattr__` with a base, a property that fails, and names from the run time."""

import sys
from typing import Any


class Base:
    kind = "base"

    def __init__(self) -> None:
        self.own = 1

    def __getattr__(self, name: str) -> int:
        if name.startswith("_"):
            raise AttributeError(f"{type(self).__name__} hides {name}")
        return len(name)

    @property
    def broken(self) -> int:
        raise AttributeError("inside")

    def method(self) -> str:
        return "method"


class Below(Base):
    def __init__(self) -> None:
        super().__init__()
        self.extra = 100

    def __getattr__(self, name: str) -> int:
        return super().__getattr__(name) * 10


def show(it: Base) -> None:
    print(it.own, it.extra, it.missing, it.broken, it.kind, it.method())
    try:
        print(it._hidden)
    except AttributeError as error:
        print(error)
    for name in ["own", "extra", "kind", "wrong", "broken", "_x"]:
        print(name, hasattr(it, name), getattr(it, name, None))


show(Base())
show(Below())
