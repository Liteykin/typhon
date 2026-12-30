import bz2
import lzma
import os
import tempfile
import zlib
from collections.abc import Callable
from io import BytesIO

# What `xz` and `lzma` make of some lines.
XZ = (
    b'\xfd7zXZ\x00\x00\x04\xe6\xd6\xb4F\x02\x00!\x01\x16\x00\x00\x00t/\xe5\xa3'
    b'\xe0\x01\xd6\x00\x86]\x006\x1aJ\x1f\x08\xa0%\xc1\xde\x94\xba\x90\xd9\xaf\x08\x88\x0b'
    b'\xe2<\xaf\x8e\x1aj\x9f\x83n \x98jQ\x94\xd4\xc1Q\xd3\x9eS\x808\xaf_'
    b'$\x8d\xd4\x96\x95R\x1f\xdd\xdf4G\x8a\xe7\xe5.&\xdb\xd0\x89\xb0a\xf6=\xb3'
    b'\xdf7\xd9\x1a%\x89\x87\x9d\xf2\xe6.T"\xd5*\xe5\x1f[\xbf\x02i \x11\x93'
    b'\x12\x96\xedD\x0ey\x9bQ\xffaR\xd24\xc9$]\xd8\xa6\xf3WV\xf6\xba~'
    b'"@\xc7\x0e\x82\x96Xo\x8bzY\x9a\xf0\x91\xa8\xa8\xa4\xf7V\xb4\x00\x00\x00\x00'
    b'\xf7\xa4\xf4G\x84n\xde7\x00\x01\xa2\x01\xd7\x03\x00\x00\xf1r$\x13\xb1\xc4g\xfb'
    b'\x02\x00\x00\x00\x00\x04YZ'
)  # fmt: skip
OLDER = (
    b']\x00\x00\x80\x00\xff\xff\xff\xff\xff\xff\xff\xff\x006\x1aJ\x1f\x08\xa0%\xc1\xde\x94'
    b'\xba\x90\xd9\xaf\x08\x88\x0b\xe2<\xaf\x8e\x1aj\x9f\x83n \x98jQ\x94\xd4\xc1Q'
    b'\xd3\x9eS\x808\xaf_$\x8d\xd4\x96\x95R\x1f\xdd\xdf4G\x8a\xe7\xe5.&\xdb'
    b'\xd0\x89\xb0a\xf6=\xb3\xdf7\xd9\x1a%\x89\x87\x9d\xf2\xe6.T"\xd5*\xe5\x1f'
    b'[\xbf\x02i \x11\x93\x12\x96\xedD\x0ey\x9bQ\xffaR\xd24\xc9$]\xd8'
    b'\xa6\xf3WV\xf6\xba~"@\xc7\x0e\x82\x96Xo\x8bzY\x9a\xf0\x91\xa8\xa8\xa5'
    b'\x0f\xb01\xce\xff\xf7\x12\xf0\xe7'
)  # fmt: skip
SHORT = (
    b'\xfd7zXZ\x00\x00\x01i"\xde6\x02\x00!\x01\x16\x00\x00\x00t/\xe5\xa3'
    b'\x01\x00\x02abc\x00\x00\xc2A$5\x00\x01\x17\x03\x07`\x0c\xbc\x90B\x99\r'
    b'\x01\x00\x00\x00\x00\x01YZ'
)  # fmt: skip


def attempt(act: Callable[[], object]) -> None:
    try:
        print(act())
    except lzma.LZMAError as error:
        print("LZMAError", error)
    except EOFError as error:
        print("EOFError", error)
    except OSError as error:
        print(type(error).__name__, str(error).split(": ")[0])
    except ValueError as error:
        print("ValueError", error)


text = b"".join([f"line {number * number % 97}\n".encode() for number in range(60)])
print(lzma.decompress(XZ) == text, lzma.decompress(OLDER) == text, lzma.decompress(SHORT + XZ)[:20])
print(lzma.decompress(SHORT, lzma.FORMAT_XZ), lzma.decompress(bytearray(OLDER), format=lzma.FORMAT_ALONE)[:5])
for data in (b"", b"a", b"abcdef", XZ[:-1], XZ + b"rest", XZ + bytes(4), SHORT[:-9] + b"1" + SHORT[-8:], OLDER[:20]):
    attempt(lambda: len(lzma.decompress(data)))
    attempt(lambda: len(lzma.LZMAFile(BytesIO(data)).read()))
attempt(lambda: lzma.decompress(XZ, lzma.FORMAT_ALONE))
attempt(lambda: lzma.decompress(XZ, 7))
reader = lzma.LZMADecompressor()
print(reader.check, reader.decompress(XZ[:50]), reader.check, reader.needs_input, reader.eof)
print(reader.decompress(XZ[50:] + b"rest", 20), reader.needs_input, reader.eof, reader.unused_data)
print(len(reader.decompress(b"")), reader.needs_input, reader.eof, reader.unused_data)
attempt(lambda: reader.decompress(b"more"))
print(lzma.is_check_supported(lzma.CHECK_CRC64), lzma.is_check_supported(5), lzma.PRESET_DEFAULT, lzma.FILTER_LZMA2)

for data in (b"", b"abc", b"a" * 1000, bytes(range(256)) * 9, text * 50, b"abcab" * 700):
    for level in (1, 5, 9):
        packed = bz2.compress(data, level)
        print(len(packed), zlib.crc32(packed), bz2.decompress(packed) == data, end=" ")
    print()
packed = bz2.compress(text)
for data in (b"", b"BZ", b"abcdef", packed[:-1], packed + b"rest", packed * 2, packed[:40] + b"1" + packed[41:]):
    attempt(lambda: len(bz2.decompress(data)))
    attempt(lambda: len(bz2.BZ2File(BytesIO(data)).read()))
attempt(lambda: bz2.compress(b"a", 10))
maker = bz2.BZ2Compressor(2)
print(maker.compress(b"one"), maker.compress(b"two"), maker.flush())
attempt(lambda: maker.compress(b"three"))
attempt(lambda: maker.flush())
opener = bz2.BZ2Decompressor()
print(opener.decompress(packed + b"rest", 9), opener.needs_input, opener.eof, len(opener.decompress(b"")), opener.eof)
print(opener.unused_data)
attempt(lambda: opener.decompress(b"more"))

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "words.xz")
    with open(path, "wb") as file:
        file.write(XZ)
    with lzma.open(path) as source:
        print(source.readline(), source.read(5), source.tell(), source.seek(3), source.read(4), source.mode)
        print(len(source.readlines()), source.readable(), source.writable(), source.seekable())
        attempt(lambda: source.write(b"a"))
    attempt(lambda: source.read())
    with lzma.open(path, "rt", encoding="utf-8") as words:
        print([line.strip() for line in words][:4])
    attempt(lambda: lzma.open(path, "q").mode)
    attempt(lambda: lzma.open(path, preset=3).mode)
    path = os.path.join(folder, "words.bz2")
    with bz2.open(path, "wt", encoding="utf-8") as words:
        print(words.write("one\ntwo\n"))
    with bz2.open(path, "ab") as target:
        print(target.write(b"three"), target.tell(), target.mode, os.path.basename(target.name))
        attempt(lambda: target.read())
        attempt(lambda: target.seek(0))
    with bz2.open(path) as origin:
        print(origin.readlines(), origin.seek(1), origin.read(), origin.seek(-4, 1), origin.read(2), origin.seek(0, 2))
        attempt(lambda: origin.write(b"a"))
    with bz2.BZ2File(path) as origin:
        for line in origin:
            print(line)
    attempt(lambda: bz2.open(path, "rbt").mode)
    attempt(lambda: bz2.open(path + "x").mode)
