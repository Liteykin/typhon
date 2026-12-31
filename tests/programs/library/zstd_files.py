"""Files that `compression.zstd` reads and writes."""
import io
import os
import tempfile
from compression import zstd
from compression.zstd import CompressionParameter, ZstdDict, ZstdFile

lines = b"".join(b"line %d of many\n" % number for number in range(3000))
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "lines.zst")
    with zstd.open(path, "wb", level=5) as file:
        print(file.mode, file.name == path, file.writable(), file.readable(), file.seekable(), file.closed)
        for at in range(0, len(lines), 1000):
            file.write(lines[at:at + 1000])
        print(file.tell())
        try:
            file.read()
        except io.UnsupportedOperation as error:
            print(error)
    print(file.closed, os.path.getsize(path) < len(lines) // 4)
    with ZstdFile(path) as file:
        print(file.mode, file.readable(), file.writable(), file.seekable())
        print(file.readline(), file.read(4), file.tell(), file.peek(1)[:4], file.readline())
        print(file.seek(-14, io.SEEK_END), file.read(), file.read(), file.seek(0), file.read() == lines)
        file.flush()
        try:
            file.write(b"abc")
        except io.UnsupportedOperation as error:
            print(error)
    with zstd.open(path, "ab", options={CompressionParameter.checksum_flag: 1}) as file:
        file.write(b"one more\n")
    with zstd.open(path) as file:
        print(sum(1 for _ in file))
    with zstd.open(path, "rt", encoding="ascii") as text:
        print(text.readline(), text.read()[-9:], end="")
    with zstd.open(path, "wt", encoding="utf-8", newline="\r\n") as text:
        text.write("\u00e4 text\nof two lines\n")
    with open(path, "rb") as plain:
        print(zstd.decompress(plain.read()))
    try:
        zstd.open(path, "xb")
    except FileExistsError:
        print("it is there")
    with open(path, "wb") as plain:
        plain.write(zstd.compress(lines)[:-5])
    with zstd.open(path) as file:
        try:
            while part := file.read(10000):
                pass
        except EOFError as error:
            print(error)

known = ZstdDict(b"what many lines have in common", is_raw=True)
memory = io.BytesIO()
with ZstdFile(memory, "w", zstd_dict=known) as file:
    file.write(b"what many lines")
    file.flush()
    first = memory.tell()
    file.flush()
    print(memory.tell() == first > 0)
    file.flush(file.FLUSH_FRAME)
    print(memory.tell() > first)
    file.write(b" have in common")
    try:
        file.flush(5)
    except ValueError as error:
        print(error)
print(memory.closed, zstd.decompress(memory.getvalue(), known))
memory.seek(0)
with ZstdFile(memory, "rb", zstd_dict=known) as file:
    print(file.read())
try:
    file.read()
except ValueError as error:
    print(error)
memory.seek(0)
with ZstdFile(memory) as file:
    try:
        print(file.read(5))
    except zstd.ZstdError as error:
        print(type(error).__name__)
for mode in ("q", "rbt"):
    try:
        zstd.open(memory, mode)
    except ValueError as error:
        print(error)
try:
    zstd.open(memory, "rb", encoding="utf-8")
except ValueError as error:
    print(error)
try:
    ZstdFile(memory, level=3)
except TypeError as error:
    print(error)
