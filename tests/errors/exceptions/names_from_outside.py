"""An exception with the name of something outside of its function, or of a function next to it."""

import sys

found = "module"
count = len(sys.argv)


def number() -> int:
    return 1


def _() -> int:
    return 2


def variable_after() -> None:
    try:
        print(int("one"))
    except ValueError as found:
        print(found)
    print(found)


def variable_before() -> None:
    print(found)
    try:
        print(int("one"))
    except ValueError as found:
        print(found)


def function_after() -> None:
    try:
        print(int("one"))
    except ValueError as number:
        print(number)
    print(number())


def builtin_after() -> None:
    try:
        print(int("one"))
    except ValueError as len:
        print(len)
    print(len("one"))


def right() -> list[str]:
    try:
        print(int("one"))
    except ValueError as found:
        print(found)
    show = lambda found: found + 1
    print(show(count))
    return [found for found in ["a", "b"]]


try:
    print(int("one"))
except ValueError as number:
    print(number)
try:
    print(int("one"))
except ValueError as _:
    print("no number")

print(_())
variable_after()
variable_before()
function_after()
builtin_after()
print(right())
