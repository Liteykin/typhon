"""Files with bytes, in every mode."""

import os
import tempfile

# The place is another one every time, so it is never printed.
FOLDER = tempfile.mkdtemp()
PATH = os.path.join(FOLDER, "numbers.bin")
for _ in range(1):
    with open(PATH, "wb") as w:
        print(type(w).__name__, w.mode, w.readable(), w.writable(), w.seekable(), w.closed, w.isatty())
        print(
            w.write(b"one\r\ntwo\nthree\xff\n\n"),
            w.tell(),
            w.seek(4),
            w.write(bytearray(b"XY")),
            w.tell(),
            w.seek(0, 2),
        )
        try:
            w.seek(-2)
        except OSError as e:
            print(type(e).__name__, e)
        try:
            w.seek(0, 7)
        except ValueError as e:
            print(e)
        try:
            w.read()
        except OSError as e:
            print(type(e).__name__, e)
        w.writelines([b"a", b"b\n"])
    print(w.closed)
    for f in [lambda: w.write(b"a"), lambda: w.tell(), lambda: w.seek(0)]:
        try:
            print(f())
        except ValueError as e:
            print(e)
with open(PATH, "rb") as r:
    print(type(r).__name__, r.mode, r.readable(), r.writable(), r.seekable(), r.closed, r.isatty())
    print(
        r.read(3),
        r.read(0),
        r.readline(),
        r.readline(2),
        r.readlines(),
        r.tell(),
        r.seek(-2, 1),
        r.read(),
        r.read(),
        r.seek(-3, 2),
        next(r),
    )
    r.seek(0)
    for line in r:
        print(line, r.tell())
    r.seek(2)
    print(r.readlines(3), r.readline(0), r.read(-1), r.read(None))
with open(PATH, "r+b") as b:
    print(type(b).__name__, b.mode, b.read(2), b.write(b"--"), b.tell(), b.read(4), b.seek(0), b.read())
    b.write(b"end")
    print(b.tell(), b.seek(-5, 1), b.read())
with open(PATH, "ab") as a:
    print(a.tell(), a.write(b"more"), a.tell(), a.mode)
with open(PATH, "ab+") as c:
    print(c.tell(), c.seek(1), c.read(3), c.write(b"!"), c.tell(), c.seek(0), c.read(), c.mode)
with open(PATH, "w+b") as c:
    print(c.mode, c.read(), c.write(b"\0" * 5), c.seek(1), c.read(2))
# The last line has no end, and is longer than what is read at a time.
for size in (1, 8192, 300000):
    with open(PATH, "wb") as w:
        w.write(b"one\n" + b"x" * size)
    with open(PATH, "rb") as r:
        print(r.readline(), len(r.readline()), r.readline(), r.seek(4), len(r.readline(size)), r.readline(5), r.seek(5))
        print(len(r.readline(size + 1)), r.seek(0), [len(line) for line in r], r.tell())
os.remove(PATH)
try:
    open(PATH, "rb")
except FileNotFoundError as e:
    print(str(e)[:38])
with open(PATH, "xb") as x:
    print(x.mode)
try:
    open(PATH, mode="xb")
except FileExistsError as e:
    print(str(e)[:20])
os.remove(PATH)
os.rmdir(FOLDER)
