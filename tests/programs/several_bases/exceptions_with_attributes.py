"""Exceptions with another base that has attributes and methods of its own."""

import sys

count = len(sys.argv)


class Mixin:
    kind = "mixin"

    def __init__(self) -> None:
        self.seen: list[str] = []

    def __str__(self) -> str:
        return f"{self.kind} {self.seen}"

    def add(self, text: str) -> None:
        self.seen.append(text)


class After(ValueError, Mixin):
    def __init__(self, message: str, number: int) -> None:
        Mixin.__init__(self)
        self.add(message)
        self.number = number


class Before(Mixin, KeyError):
    def __init__(self, message: str) -> None:
        super().__init__()
        self.add(message)


class Both(Before):
    kind = "both"

    def __init__(self, message: str) -> None:
        super().__init__(message)
        KeyError.__init__(self, message, count)


class Coded:
    code_name = "none"

    def __init__(self, name: str) -> None:
        self.code_name = name


class Leave(SystemExit, Coded):
    def __init__(self, code: int) -> None:
        SystemExit.__init__(self, code)
        Coded.__init__(self, f"code {code}")


after = After("a", count)
print(repr(after), str(after), after.seen, after.number)
before = Before("b")
print(repr(before), str(before), before.seen)
both = Both("c")
print(repr(both), str(both), both.seen)
for error in after, before, both:
    try:
        raise error
    except LookupError as found:
        print("lookup", found, isinstance(found, Mixin))
    except ValueError as found:
        print("value", found, isinstance(found, Mixin))
try:
    raise Leave(count + 2)
except SystemExit as leave:
    print(repr(leave), leave.code, isinstance(leave, Coded) and leave.code_name)
