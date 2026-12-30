"""Files of `bz2` give what is there without waiting for more, and read several streams."""
import bz2
import io

DATA = b"".join([f"line {at} {'x' * (at % 7)}\n".encode() for at in range(300)])
file = bz2.BZ2File(io.BytesIO(bz2.compress(DATA)))
room = bytearray(5)
print(file.peek(4)[:4], file.read1(6), file.readinto(room), room, file.readinto1(room), room)
print(file.tell(), file.seek(-3, io.SEEK_END), file.peek(9), file.read1(), file.read1(), file.peek())
print(file.mode, file.readable(), file.writable(), file.seekable())
file.close()
print(file.closed)
for wrong in (file.peek, file.read1, file.tell):
    try:
        print(wrong())
    except ValueError as error:
        print(error)

both = bz2.compress(b"one") + bz2.compress(b"two")
print(bz2.BZ2File(io.BytesIO(both)).read(), bz2.BZ2File(io.BytesIO(both + b"no stream")).read())
try:
    bz2.BZ2File(io.BytesIO(both[:-4])).read()
except EOFError as error:
    print(error)
try:
    bz2.BZ2File(io.BytesIO(b"no stream")).read()
except OSError as error:
    print(error)

out = io.BytesIO()
with bz2.BZ2File(out, "w", compresslevel=3) as file:
    print(file.write(DATA), file.write(b""), file.tell(), file.mode, file.seekable())
    for name in ("read", "seek"):
        try:
            print(file.read(1) if name == "read" else file.seek(0))
        except io.UnsupportedOperation as error:
            print(error)
print(out.getvalue() == bz2.compress(DATA, 3), out.closed)
for mode, level in (("q", 9), ("r", 0), ("rw", 9), ("", 9)):
    try:
        print(bz2.BZ2File(io.BytesIO(both), mode, compresslevel=level).read())
    except ValueError as error:
        print(error)
