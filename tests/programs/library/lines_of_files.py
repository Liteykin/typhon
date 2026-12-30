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
