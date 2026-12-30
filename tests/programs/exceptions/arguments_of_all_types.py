"""The `args` of exceptions that got more than texts, also of those that Python raises."""

import sys


class Problem(Exception):
    def __init__(self, code: int, part: str) -> None:
        super().__init__(code, part)


class Plain(Exception):
    def __init__(self, code: int, name: str) -> None:
        self.code = code


size = len(sys.argv)
for error in [ValueError(3), ValueError("a", 2.5, None, True), KeyError(size), Plain(4, "n"), ValueError([1, size]), ValueError()]:
    print(type(error).__name__, error.args, len(error.args), error, repr(error))
code = Plain(4, "n").args[0]
print(code + 1)
try:
    print({1: 2}[size + 5])
except KeyError as missing:
    print(missing.args, missing.args[0] + 1)
error = ValueError("x")
error.args = ("a", 1)
print(error, repr(error), error.args)
error.args = ("one",)
print(error, repr(error), error.args)
error.args = ()
print(error, repr(error), error.args, len(str(error)))
try:
    open("/nowhere/at all")
except OSError as problem:
    number, text = problem.args
    print(number, text, problem.args, problem.filename)
