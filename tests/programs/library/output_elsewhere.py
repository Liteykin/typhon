"""Output and errors that go to a text, to a file, to each other or nowhere."""

import io
import logging
import os
import sys
import tempfile
import traceback
import warnings
from contextlib import chdir, redirect_stderr, redirect_stdout
from pprint import pprint

n = len(sys.argv)


class Loud:
    def __str__(self) -> str:
        print("inside")
        return "loud"


class Broken:
    def __str__(self) -> str:
        raise ValueError("broken")


def work(level: int) -> None:
    print("level", level)
    if level:
        work(level - 1)


print("first", end=" ")
with redirect_stdout(io.StringIO()) as out, redirect_stderr(io.StringIO()) as err:
    work(2 + n)
    print(1, Loud(), 2.5, None, [n], sep=", ", end="!")
    print()
    pprint({"a": list(range(30)), "b": "x" * 60})
    sys.stderr.write("error text\n")
    warnings.warn("careful")
    logging.warning("logged")
    try:
        print("before", Broken())
    except ValueError as error:
        traceback.print_exception(error, file=sys.stdout)
        print(error, file=sys.stderr)
    print("x" * 100000)
print("second")
text = out.getvalue()
print(text.count("\n"), len(text), text[:300])
print([line for line in text.splitlines() if "File" not in line][-6:-1])
print(len(err.getvalue().splitlines()), err.getvalue().splitlines()[0], "careful" in err.getvalue(), "logged" in err.getvalue())

folder = tempfile.mkdtemp()
with chdir(folder):
    with open("out.txt", "w") as file:
        with redirect_stdout(file) as same:
            print("to a file", same is file)
            file.write("written\n")
            print("after")
            file.flush()
            print(os.path.getsize("out.txt"))
    print(open("out.txt").read(), end="")
    os.remove("out.txt")
print(os.getcwd() != folder)
os.rmdir(folder)

with redirect_stdout(sys.stderr):
    print("this goes to the errors")
with redirect_stderr(sys.stdout):
    print("and this doesn't", file=sys.stderr)
    with redirect_stdout(io.StringIO()) as inner:
        print("hidden")
        print("shown", file=sys.stderr)
    print(inner.getvalue(), end="")
with redirect_stdout(None):
    print("nowhere")

earlier = sys.stdout
errors = sys.stderr
buffer = io.StringIO()
with redirect_stdout(buffer):
    print("in the buffer")
    print("on the screen", file=earlier)
    earlier.write("too\n")
    print(earlier.fileno(), sys.stdout is earlier)
    with redirect_stdout(io.StringIO()) as deep:
        print("deep")
        earlier.write("still\n")
    print(deep.getvalue())
print(repr(buffer.getvalue()), sys.stdout is earlier)

again = redirect_stdout(buffer)
with again:
    with again:
        print("twice")
print(buffer.getvalue().splitlines()[-1])


def fails(number: int) -> int:
    with redirect_stdout(io.StringIO()):
        print("lost")
        return 10 // number


try:
    fails(n - 1)
except ZeroDivisionError as error:
    print("caught", error)
print(fails(5))
closed = io.StringIO()
closed.close()
try:
    with redirect_stdout(closed):
        print("x")
except ValueError as error:
    print(error)
with redirect_stdout(io.StringIO()) as answer:
    sys.exit(print("the end"))
