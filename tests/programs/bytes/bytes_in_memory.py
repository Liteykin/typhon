"""Files that are only in memory, and functions that take any file with bytes."""

import io
import os
import tempfile
from typing import BinaryIO, IO

f = io.BytesIO(b"one\ntwo\nx")
print(type(f).__name__, f.readable(), f.writable(), f.seekable(), f.isatty(), f.closed)
print(
    f.read(3), f.readline(), f.readline(2), f.readlines(), f.seek(20), f.write(b"ab"), f.tell(),
    f.getvalue(), f.seek(-2, 1), f.seek(-200, 1), f.seek(-3, 2), next(f), f.truncate(4),
    f.getvalue(), f.tell(),
)
for bad in [lambda: f.seek(-2), lambda: f.seek(0, 7), lambda: f.truncate(-4), lambda: f.fileno()]:
    try:
        print(bad())
    except (ValueError, OSError) as e:
        print(type(e).__name__, e)
f.seek(1)
print(f.write(bytearray(b"ZZ")), f.getvalue(), f.write(b"longer than that"), f.getvalue())


def copy(a: BinaryIO, b: BinaryIO, size: int = 4) -> int:
    count = 0
    while chunk := a.read(size):
        count += b.write(chunk)
    return count


def show(a: IO[bytes]) -> None:
    a.seek(0)
    for line in a:
        print("line", line)


a, b = io.BytesIO(b"hello\nworld"), io.BytesIO()
print(copy(a, b), b.getvalue())
show(b)
FOLDER = tempfile.mkdtemp()
PATH = os.path.join(FOLDER, "large.bin")
big = bytes(range(256)) * 1000
with open(PATH, "wb") as out:
    print(copy(io.BytesIO(big), out, 70000), out.write(big), out.tell())
with open(PATH, "rb") as inp:
    print(len(inp.read(10)), inp.read() == (big + big)[10:], inp.read())
    inp.seek(0)
    print(
        inp.read(100000) == big[:100000],
        inp.tell(),
        inp.read(3),
        inp.read(200000) == (big + big)[100003:300003],
        inp.tell(),
    )
    show(io.BytesIO(b"x\n\ny"))
with open(PATH, "rb") as inp:
    a2 = io.BytesIO()
    print(copy(inp, a2, 1 << 16), a2.getvalue() == big + big)
f.close()
try:
    f.read()
except ValueError as e:
    print(e)
data = open(PATH, "rb").read()
print(len(data), data[:4], sum(data[:1000]))
os.remove(PATH)
os.rmdir(FOLDER)

gap = io.BytesIO()
gap.seek(2)
gap.write(b"abc")
print(gap.getvalue())
