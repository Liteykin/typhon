"""The lines of several files with `fileinput`, also with changes in the files themselves."""

import fileinput
import os
import sys
import tempfile
from contextlib import chdir

n = len(sys.argv)


def write(name: str, text: str) -> None:
    with open(name, "w") as file:
        file.write(text)


def look(names: list[str]) -> None:
    for name in names:
        with open(name) as file:
            print(name, repr(file.read()))
    print(sorted(os.listdir(".")))


with tempfile.TemporaryDirectory() as folder, chdir(folder):
    write("a", "a1\na2\n")
    write("b", "b1\nb2" * n)
    write("empty", "")
    for ask in (fileinput.lineno, fileinput.filelineno, fileinput.fileno):
        try:
            print(ask())
        except RuntimeError as error:
            print(error)
    for line in fileinput.input(["a", "empty", "b"]):
        first = "*" if fileinput.isfirstline() else " "
        print(first, fileinput.filename(), fileinput.lineno(), fileinput.filelineno(), repr(line), fileinput.isstdin())
    print(fileinput.filename(), fileinput.lineno(), fileinput.fileno())
    fileinput.close()
    try:
        fileinput.filename()
    except RuntimeError as error:
        print(error)
    with fileinput.input(("a", "b")) as lines:
        print(lines.filename(), lines.lineno(), lines.isfirstline())
        print(next(lines), end="")
        try:
            fileinput.input("a")
        except RuntimeError as error:
            print(error)
        lines.nextfile()
        print(lines.filename(), lines.lineno())
        print([line for line in lines], lines.filename())

    with fileinput.input("a", inplace=True) as lines:
        for line in lines:
            print(lines.lineno(), line.upper(), end="")
    look(["a"])
    with fileinput.FileInput(files=["a", "b"], inplace=True, backup=".old") as lines:
        for line in lines:
            if lines.filename() == "a" and lines.filelineno() == 2:
                continue
            sys.stdout.write(line.replace("1", "one"))
    look(["a", "a.old", "b", "b.old"])
    for line in fileinput.input(["b"], inplace=True):
        print(line.rstrip("\n") + "!")
    look(["b"])
    lines = fileinput.FileInput(["a", "missing", "b"])
    for _ in range(4):
        try:
            print(repr(lines.readline()))
        except FileNotFoundError as error:
            print(error)
    lines.close()
    print(repr(lines.readline()))
    print(list(fileinput.input([])))

    # A dash is what comes in, and so is no name at all.
    with open("b") as source:
        os.dup2(source.fileno(), 0)
    sys.argv[1:] = ["a", "-"] * n
    with fileinput.input() as lines:
        print(next(lines), lines.isstdin())
        fileinput.nextfile()
        for line in lines:
            print(repr(line), fileinput.isstdin(), fileinput.filename(), fileinput.fileno())
    with open("wrong", "wb") as file:
        file.write(b"a\xffb\n")
    for hook in (fileinput.hook_encoded("utf-8", "replace"), fileinput.hook_encoded("utf-8")):
        try:
            print([ascii(line) for line in fileinput.FileInput("wrong", openhook=hook)])
        except UnicodeDecodeError as error:
            print(error)
    with fileinput.hook_compressed("wrong", "r", encoding="utf-8", errors="ignore") as lines:
        print(list(lines))
    del sys.argv[1:]
    print([line for line in fileinput.input()], fileinput.isstdin(), fileinput.filename())
    # Windows only deletes files that nothing reads any more.
    with open(os.devnull) as nothing:
        os.dup2(nothing.fileno(), 0)


def in_place() -> None:
    with tempfile.TemporaryDirectory() as top:
        path = os.path.join(top, "a.txt")
        with open(path, "w") as file:
            file.write("one\ntwo\n")
        with open(path + ".bak", "w") as file:
            file.write("old")
        with fileinput.input([path], inplace=True) as lines:
            for line in lines:
                print(line.upper(), end="")
                # Windows doesn't delete what is still open.
                if lines.isfirstline() and os.name != "nt":
                    os.unlink(path + ".bak")
        with open(path) as file:
            print(file.read(), os.listdir(top))


in_place()
