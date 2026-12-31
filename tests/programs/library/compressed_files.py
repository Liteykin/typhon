# Only on Unix: Python uses another library on Windows, which finds other ways to say the same.
import gzip
import os
import tempfile
import zlib
from collections.abc import Callable
from io import BytesIO


def attempt(act: Callable[[], object]) -> None:
    try:
        print(act())
    except zlib.error as error:
        print("zlib.error", error)
    except EOFError as error:
        print("EOFError", error)
    except OSError as error:
        print(type(error).__name__, str(error).split(": ")[0], error.errno)
    except ValueError as error:
        print("ValueError", error)


def unpacked(data: bytes) -> bytes:
    return gzip.GzipFile(fileobj=BytesIO(data)).read()


text = "".join([f"line {number * number}\n" for number in range(300)]).encode()
for level in (1, 2, 5, 6, 9):
    packed = gzip.compress(text, level)
    print(level, len(packed), packed[:10], zlib.crc32(packed), gzip.decompress(packed) == text)
print(gzip.compress(b"", mtime=12345), gzip.compress(bytearray(b"abc")))

store = BytesIO()
with gzip.GzipFile("folder/b.txt.gz", "wb", fileobj=store, mtime=7) as file:
    print(file.write(b"abc"), file.name, file.mode, file.tell())
    file.write(b"def")
    file.flush()
    file.seek(10)
    print(file.tell(), file.readable(), file.writable(), file.seekable(), file.closed)
    attempt(lambda: file.read())
    attempt(lambda: file.seek(3))
    attempt(lambda: file.seek(0, 2))
attempt(lambda: file.write(b"x"))
packed = store.getvalue()
print(file.closed, store.closed, packed)

for data in (
    b"", b"a", b"abcdef", packed[:-1], packed[:-9], packed + b"\0\0", packed + b"x", packed * 2, packed[:5],
    packed[:-5] + b"1234x", packed[:-1] + b"1", b"\x1f\x8b\x07" + bytes(20), packed + b"\0\0" + packed,
):  # fmt: skip
    attempt(lambda: unpacked(data))

reader = gzip.GzipFile(fileobj=BytesIO(gzip.compress(text, mtime=99)))
print(repr(reader.name), reader.mode, reader.mtime, reader.read(7), reader.mtime, reader.tell())
print(reader.readline(), reader.readline(3), reader.seek(100), reader.read(5), reader.seek(-3, 1), reader.read(3))
print(reader.seek(0), reader.readline(), len(reader.readlines()), reader.read(), reader.seek(10**6))
attempt(lambda: reader.write(b"a"))
reader.close()
attempt(lambda: reader.read())

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "words.txt.gz")
    with gzip.open(path, "wb") as output:
        output.write(b"one\ntwo\n")
    with gzip.open(path, "ab") as output:
        output.write(b"three\r\nfour")
    with gzip.open(path) as source:
        print([line for line in source], os.path.basename(source.name))
    with gzip.open(path, "rt") as words:
        print([line for line in words])
    with gzip.open(path, "rt", newline="") as words:
        print(words.read(5), words.readline(), words.readlines())
    with gzip.open(path, "wt", encoding="utf-8", newline="\r\n") as words:
        print(words.write("héllo\nwörld\n"), words.writable())
        print("printed", 1.5, file=words)
    with gzip.open(path, "rb") as source:
        print(source.read())
    with gzip.open(path, "rt", encoding="ascii") as words:
        attempt(lambda: words.read())
    attempt(lambda: gzip.open(os.path.join(folder, "missing")).name == "")
    attempt(lambda: gzip.open(path, "xb").name == "")
    attempt(lambda: gzip.open(path, encoding="utf-8").name == "")
    attempt(lambda: gzip.GzipFile(path, "t").name == "")
