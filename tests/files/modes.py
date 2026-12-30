"""What `open` accepts, and what files do then."""

import sys
import io


def attempt(path: str, mode: str) -> None:
    try:
        with open(path, mode) as f:
            print(path, mode, "opened", f.mode, f.name, f.encoding, f.errors)
    except ValueError as e:
        print(path, mode, type(e).__name__, e)
    except OSError as e:
        print(path, mode, type(e).__name__, e)


def show(path: str, newline: str | None) -> None:
    with open(path, newline=newline) as f:
        print(repr(newline), [line for line in f])
    with open(path, newline=newline) as f:
        print(repr(newline), repr(f.read()))
    with open(path, newline=newline) as f:
        print(repr(newline), f.readlines(), repr(f.read()), repr(f.readline()))
    with open(path, newline=newline) as f:
        print(repr(f.read(3)), repr(f.readline(2)), repr(f.readline()), repr(f.read(0)), repr(f.read(1)), f.read())


attempt("x1.txt", "x")
attempt("x1.txt", "x")
attempt("none.txt", "r")
attempt("none/none.txt", "w")
attempt(".", "r")
attempt(".", "w")
attempt("/etc/hosts", "w")
attempt("/etc/hosts/a", "r")
for mode in ["q", "rr", "U", "rw", "", "+", "wt", "tr", "r+", "w+", "a+", "ra", "wx", "r+w", "t", "++r"]:
    attempt("x1.txt", mode)
attempt("a\0b", "r")
try:
    open("x1.txt", encoding="utf8", newline="q")
except ValueError as e:
    print(e)
try:
    open("x1.txt", buffering=0)
except ValueError as e:
    print(e)

with open("lines.txt", "w", newline="") as f:
    print(f.write("one\r\ntwo\rthree\n\nfünf €\r\n\r\r\nend"))
for newline in [None, "", "\n", "\r", "\r\n"]:
    show("lines.txt", newline)
for newline in [None, "", "\n", "\r", "\r\n"]:
    with open("out.txt", "w", newline=newline) as f:
        f.write("a\nb\r\n")
        f.writelines(["x\n", "y"])
    with open("out.txt", newline="") as f:
        print(repr(newline), repr(f.read()))

with open("plus.txt", "w+") as f:
    f.write("hello\nworld\n")
    print(f.tell())
    print(f.seek(0))
    print(f.readline(), end="")
    print(f.tell())
    f.seek(0, 2)
    f.write("!!")
    f.seek(0)
    print(repr(f.read()))
    f.seek(6)
    f.write("W")
    f.seek(0, 2)
    f.write("end")
    f.seek(0)
    print(f.read())
with open("plus.txt", "a") as f:
    print(f.tell())
    f.write("more")
    print(f.tell())
with open("plus.txt", "r+") as f:
    f.write("J")
    f.flush()
    f.seek(0)
    print(f.readlines())
with open("plus.txt", "a+") as f:
    print(repr(f.read()), f.tell())
    f.seek(3)
    print(repr(f.read(4)))

f = open("plus.txt")
print(f, f.closed, f.readable(), f.writable(), f.seekable(), f.isatty())
try:
    f.write("x")
except io.UnsupportedOperation as e:
    print("unsupported", e)
try:
    f.write("x")
except OSError as e:
    print("os", e)
try:
    f.write("x")
except ValueError as e:
    print("value", e)
for offset, whence in [(-1, 0), (1, 1), (1, 2), (0, 5), (0, 1), (0, 2), (2, 0)]:
    try:
        print(f.seek(offset, whence))
    except ValueError as e:
        print(type(e).__name__, e)
    except OSError as e:
        print(type(e).__name__, e)
print(next(f), end="")
try:
    print(f.tell())
except OSError as e:
    print(type(e).__name__, e)
for line in f:
    print("rest", line, end="")
print()
print(f.tell())
f.close()
f.close()
print(f.closed)
for what in range(9):
    try:
        if what == 0:
            f.read()
        elif what == 1:
            f.readline()
        elif what == 2:
            f.seek(0)
        elif what == 3:
            f.flush()
        elif what == 4:
            f.tell()
        elif what == 5:
            next(f)
        elif what == 6:
            f.write("a")
        elif what == 7:
            f.fileno()
        else:
            f.readable()
    except ValueError as e:
        print(what, e)
try:
    with f:
        print("inside")
except ValueError as e:
    print(e)
with open("plus.txt", "w") as f:
    try:
        f.read()
    except io.UnsupportedOperation as e:
        print(e)
    try:
        for line in f:
            print(line)
    except io.UnsupportedOperation as e:
        print(e)

print(open("lines.txt").read().count("\n"))
open("lost.txt", "w").write("written by an object that is gone")
print(open("lost.txt").read())


def early() -> str:
    with open("lost.txt") as f:
        for line in f:
            return line
    return ""


print(early())
files = [open(f"many{i}.txt", "w") for i in range(20)]
for i, f in enumerate(files):
    print(i, "of", 20, file=f)
files.clear()
for i in range(20):
    with open(f"many{i}.txt") as f:
        print(f.read(), end="")
print("a", "b", sep="-", end="!\n", file=sys.stdout, flush=True)
print("done", flush=True)
sys.stdout.write("direct\n")
sys.stderr.write("error\n")
print(sys.stdout.name, sys.stdout.mode, sys.stdout.encoding, sys.stdin.name)
