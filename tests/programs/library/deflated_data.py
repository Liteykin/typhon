# Only on Unix: Python uses another library on Windows, which finds other ways to say the same.
import zlib
from collections.abc import Callable


def attempt(act: Callable[[], object]) -> None:
    try:
        print(act())
    except zlib.error as error:
        print("error", error)
    except ValueError as error:
        print("ValueError", error)


text = b"".join([f"{number % 7 * number} bottles of beer\n".encode() for number in range(2000)])
for data in (b"", b"abc", text, bytes(range(256)) * 5, b"a" * 70000):
    for level in (-1, 1, 3, 4, 6, 9):
        packed = zlib.compress(data, level)
        print(len(packed), zlib.crc32(packed), zlib.decompress(packed) == data, end=" ")
    print(zlib.adler32(data), zlib.adler32(bytearray(data), 5), zlib.crc32(data, 7))
for bits in (8, 9, 12, 15, 31, 25, -9, -15):
    print(bits, zlib.compress(b"hello hello hello", wbits=bits))
print(zlib.decompress(zlib.compress(b"abc", wbits=31), 47), zlib.decompress(zlib.compress(b"abc", wbits=-15), -15))

made = zlib.compressobj(6, zlib.DEFLATED, 15, 8, zlib.Z_DEFAULT_STRATEGY)
packed = made.compress(b"aaaaaaaaaa") + made.flush(zlib.Z_SYNC_FLUSH)
other = made.copy()
packed += made.compress(b"b") + made.flush(zlib.Z_FULL_FLUSH) + made.flush(zlib.Z_FULL_FLUSH) + made.flush()
print(packed, other.compress(b"c") + other.flush())
attempt(lambda: made.flush())
attempt(lambda: made.compress(b"x"))
attempt(lambda: made.copy())

reader = zlib.decompressobj()
print(reader.decompress(packed[:5]), reader.decompress(packed[5:] + b"rest", 3), reader.unconsumed_tail, reader.eof)
twin = reader.copy()
print(reader.decompress(reader.unconsumed_tail), reader.unused_data, reader.eof, reader.flush(), twin.flush(), twin.eof)
attempt(lambda: reader.decompress(b"more"))

known = b"some words that both sides know"
made = zlib.compressobj(zdict=known)
packed = made.compress(b"both sides know that") + made.flush()
print(packed, zlib.decompressobj(zdict=known).decompress(packed))
attempt(lambda: zlib.decompress(packed))
attempt(lambda: zlib.decompressobj(zdict=b"other").decompress(packed))

whole = zlib.compress(b"abc")
for broken in (b"", b"abc", whole[:-1], whole[:-1] + b"1", b"x\x9c\xff\xff", b"\x18\x19", b"\x79\x9c", whole + b"rest"):
    attempt(lambda: zlib.decompress(broken))
    attempt(lambda: zlib.decompressobj().decompress(broken))
attempt(lambda: zlib.compress(b"a", 10))
attempt(lambda: zlib.compressobj(wbits=7).flush())
attempt(lambda: zlib.compressobj(memLevel=10).flush())
attempt(lambda: zlib.decompress(whole, 7))
attempt(lambda: zlib.decompress(whole, 9))
attempt(lambda: zlib.decompress(whole, bufsize=-1))
attempt(lambda: zlib.decompressobj().decompress(whole, -1))
attempt(lambda: zlib.decompressobj().flush(0))
print(zlib.MAX_WBITS, zlib.DEF_MEM_LEVEL, zlib.DEF_BUF_SIZE, zlib.Z_BEST_COMPRESSION, zlib.Z_RLE, zlib.Z_FIXED)
