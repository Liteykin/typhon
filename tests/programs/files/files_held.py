"""When files close that nobody closes."""

import os
import sys
import tempfile

n = len(sys.argv)
folder = tempfile.mkdtemp()
path = os.path.join(folder, "words.txt")


def content() -> str:
    with open(path) as file:
        return file.read()


def in_function() -> int:
    """The file is open until the function ends."""
    file = open(path, "w")
    file.write("function\n")
    print(repr(content()))
    return n


def by_number() -> None:
    file = open(path, "wb")
    number = file.fileno()
    print(os.write(number, b"by number\n"))


def in_branch(which: int) -> None:
    if which > n:
        file = open(path, "w")
        number = file.fileno()
        file.write("late ")
        os.write(number, b"early ")
    print(repr(content()))


def in_loop() -> None:
    for turn in range(3):
        file = open(path, "a")
        file.write(f"{turn} ")
        print(repr(content()))
    print("after", repr(content()))


def in_try() -> None:
    try:
        file = open(path, "w")
        number = file.fileno()
        os.write(number, b"tried ")
        int(content())
    except ValueError as error:
        print(error)
    match n:
        case 1:
            other = open(path, "a")
            number = other.fileno()
            os.write(number, b"matched")
        case _:
            pass
    print(repr(content()))
    while True:
        third = open(path, "w")
        number = third.fileno()
        if os.write(number, b"looped"):
            break
    print(repr(content()))


class Log:
    def __init__(self) -> None:
        self.file = open(path, "w")

    def add(self, text: str) -> None:
        self.file.write(text)


class Kinds:
    """Attributes that get their types from how a file is opened."""

    def __init__(self, mode: str) -> None:
        self.text = open(path)
        self.data = open(path, "rb")
        self.more = open(path, encoding="utf-8", mode="a")
        self.more_data = open(path, mode="ab")
        self.other = open(path, mode)

    def show(self) -> None:
        print(self.text.read(1), self.data.read(1), self.other.read(2))
        print(self.more.write("x"), self.more_data.writable())


def in_object() -> None:
    log = Log()
    log.add("logged\n")
    print(repr(content()))


in_function()
print(repr(content()))
by_number()
print(repr(content()))
in_branch(n)
in_branch(n + 1)
in_try()
in_object()
Kinds("r" * n).show()
print(repr(content()))
print(repr(content()))

# Another value for the variable closes the first file.
out = open(path, "w")
out.write("first ")
print(repr(content()))
out = open(path, "a")
print(repr(content()))
out.write("second ")
print(repr(content()))
del out
print(repr(content()))
both = [open(path, "w")]
both[0].write("in a list")
print(repr(content()))
both.clear()
print(repr(content()))
open(path, "w").write("at once")
print(repr(content()))
os.remove(path)
in_loop()
os.remove(path)
os.rmdir(folder)
