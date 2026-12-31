# Short texts for values: only some of their parts, and only the start and the end of long texts.
from typing import Callable, final

def ShortWrite[T](x: list[T], limits: str, fill: str, indent: str) -> str: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

@final
class Repr:
    def __init__(self, *, maxlevel: int = 6, maxtuple: int = 6, maxlist: int = 6, maxarray: int = 5, maxdict: int = 4,
                 maxset: int = 6, maxfrozenset: int = 6, maxdeque: int = 6, maxstring: int = 30, maxlong: int = 40,
                 maxother: int = 30, fillvalue: str = "...", indent: int | str | None = None) -> None:
        self.maxlevel = maxlevel
        self.maxtuple = maxtuple
        self.maxlist = maxlist
        self.maxarray = maxarray
        self.maxdict = maxdict
        self.maxset = maxset
        self.maxfrozenset = maxfrozenset
        self.maxdeque = maxdeque
        self.maxstring = maxstring
        self.maxlong = maxlong
        self.maxother = maxother
        self.fillvalue = fillvalue
        self.indent = indent

    def repr[T](self, x: T) -> str:
        return self.repr1(x, self.maxlevel)

    def repr1[T](self, x: T, level: int) -> str:
        counts = [self.maxtuple, self.maxlist, self.maxdict, self.maxset, self.maxfrozenset, self.maxdeque,
                  self.maxstring, self.maxlong, self.maxother]
        RefuseLater(min(counts) >= 0, "a limit below zero is not supported yet")
        indent = self.indent
        if indent is None:
            before = ""
        elif isinstance(indent, str):
            before = "." + indent
        elif indent < 0:
            raise ValueError(f"Repr.indent cannot be negative int (was {indent!r})")
        else:
            before = "." + " " * indent
        return ShortWrite([x], f"{level} {' '.join([str(count) for count in counts])} {self.maxlevel}", self.fillvalue,
                          before)

aRepr: Repr = Repr()

def repr[T](x: T) -> str:
    return aRepr.repr(x)

def recursive_repr[T](fillvalue: str = "...") -> Callable[[Callable[[T], str]], Callable[[T], str]]:
    def around(function: Callable[[T], str]) -> Callable[[T], str]:
        running: set[int] = set()

        def shown(self: T) -> str:
            key = id(self)
            if key in running:
                return fillvalue
            running.add(key)
            try:
                return function(self)
            finally:
                running.discard(key)
        return shown
    return around
