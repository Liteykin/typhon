"""Exceptions whose `args` a program sets."""

import sys


class CommandError(Exception):
    def __init__(self, args: list[str], code: int) -> None:
        self.args = tuple(args)
        self.code = code


class Named(Exception):
    def __init__(self, name: str) -> None:
        super().__init__(name)
        self.args = (name, len(name))


class Shown(ValueError):
    def __str__(self) -> str:
        return "shown " + ", ".join(map(str, self.args))


try:
    raise CommandError(sys.argv[1:] + ["x", "y"], 3)
except CommandError as first:
    print(first.args, first.code, first, repr(first))
try:
    raise Named("abc")
except Exception as other:
    print(other.args, other, repr(other))
    other.args += (5,)
    print(other.args, other)
error = Shown("a", 2)
print(error, repr(error), error.args)
error.args = tuple("ab")
print(error, repr(error), error.args)
error.args = tuple(n * 2 for n in range(3))
print(error, repr(error), error.args)
start, *rest = error.args
print(start, rest)
