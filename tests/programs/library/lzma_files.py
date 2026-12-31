"""Files of `lzma`: written in pieces, read by lines and from any place, and several streams in one."""
import io
import lzma
import os
import tempfile

path = os.path.join(tempfile.mkdtemp(), "a.xz")
LINES = [f"line {at} " + "ab" * (at % 9) + "\n" for at in range(400)]
with lzma.open(path, "wt", encoding="utf-8") as text:
    text.writelines(LINES[:100])
with lzma.open(path, "at") as text:
    print(text.write(LINES[100]))
    text.writelines(LINES[101:])
with lzma.open(path, "rt") as text:
    print(text.readline(), list(text) == LINES[1:])
data = "".join(LINES).encode()
with lzma.LZMAFile(path) as file:
    print(file.readable(), file.writable(), file.seekable(), file.closed)
    print(file.mode, file.name == path, file.fileno() > 2)
    print(file.peek(5)[:5], file.read(8), file.read1(3), file.tell(), file.readline(), file.readline(4))
    room = bytearray(6)
    print(file.readinto(room), room, file.seek(1000), file.read(10) == data[1000:1010], file.seek(3), file.read(4))
    print(file.seek(-5, io.SEEK_END), file.read(), file.read(), file.seek(2), file.seek(3, io.SEEK_CUR), file.tell())
    print(len(file.readlines()), file.seek(10**6), file.read(1))
    try:
        file.write(b"a")
    except io.UnsupportedOperation as error:
        print(error)
print(file.closed)
try:
    file.read()
except ValueError as error:
    print(error)
with open(path, "rb") as raw:
    print(lzma.open(raw).read() == data, raw.closed)

out = io.BytesIO()
with lzma.LZMAFile(out, "w", preset=1, check=lzma.CHECK_CRC32) as file:
    print(file.write(data), file.tell(), file.writable(), file.readable(), file.mode)
    try:
        file.read()
    except io.UnsupportedOperation as error:
        print(error)
print(lzma.decompress(out.getvalue()) == data)
out = io.BytesIO()
with lzma.open(out, "wb", format=lzma.FORMAT_ALONE, preset=2) as file:
    file.write(data)
print(lzma.decompress(out.getvalue(), lzma.FORMAT_ALONE) == data)

for wrong in range(7):
    try:
        match wrong:
            case 0:
                lzma.LZMAFile(path, "rt")
            case 1:
                lzma.open(path, "rb", encoding="utf-8")
            case 2:
                lzma.open(path, "wbt")
            case 3:
                lzma.LZMAFile(path, "r", check=lzma.CHECK_CRC32)
            case 4:
                lzma.LZMAFile(path, "r", preset=3)
            case 5:
                lzma.LZMAFile(path, "x")
            case _:
                lzma.LZMAFile(path + "no")
    except (ValueError, OSError) as error:
        print(type(error).__name__, str(error).replace(repr(path)[1:-1], "PATH"))
for broken in (lzma.compress(data)[:-3], lzma.compress(data)[:40], b"no lzma at all, but some bytes", b""):
    try:
        print(len(lzma.LZMAFile(io.BytesIO(broken)).read()))
    except (lzma.LZMAError, EOFError) as error:
        print(type(error).__name__, error)
