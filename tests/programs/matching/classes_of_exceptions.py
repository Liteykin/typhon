"""Patterns with classes of exceptions, whose attributes can decide too."""

import errno


def explain(problem: Exception) -> str:
    match problem:
        case KeyError():
            return "no key"
        case OSError(errno=errno.ENOENT):
            return "no file"
        case OSError(errno=number, strerror=text):
            return f"{number}: {text}"
        case ValueError() | TypeError():
            return "a wrong value"
        case _:
            return "something else"


print(explain(KeyError("a")), explain(FileNotFoundError(2, "gone")), explain(PermissionError(13, "closed")))
print(explain(TypeError("b")), explain(RuntimeError("c")))
