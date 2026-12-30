import bz2
import sys
import zlib
from random import Random

numbers = Random(int(sys.argv[1]))
SIZES = (0, 1, 2, 3, 4, 5, 10, 100, 300, 1000, 5000, 40000, 130000)


def some_data(size: int) -> bytes:
    kind = numbers.randrange(7)
    if kind == 0:
        return numbers.randbytes(size)
    data = bytearray()
    alphabet = numbers.randbytes(numbers.randrange(1, 30))
    # Of large blocks that only repeat themselves, the C library may start with another part.
    if kind == 6 and size <= 5000:
        part = some_data(numbers.randrange(1, max(size // 2, 2)))
        return part * (size // len(part) + 1)
    while len(data) < size:
        if kind == 1:
            data.append(numbers.choice(alphabet))
        elif kind == 2:
            data.extend(bytes([numbers.choice(alphabet)]) * numbers.randrange(1, 600))
        elif len(data) == 0 or numbers.random() < 0.3:
            data.extend(numbers.randbytes(numbers.randrange(1, 20)))
        else:
            start = numbers.randrange(len(data))
            data.extend(data[start : start + numbers.randrange(1, 300)])
    return bytes(data[:size])


def pieces(data: bytes) -> list[bytes]:
    result, at = [b""], 0
    while at < len(data):
        size = numbers.choice((1, 7, 100, 3000, 100000))
        result.append(data[at : at + size])
        at += size
    return result


for _ in range(12):
    data = some_data(numbers.choice(SIZES))
    level = numbers.choice((1, 1, 2, 9))
    made = bz2.BZ2Compressor(level)
    packed = b""
    for piece in pieces(data):
        packed += made.compress(piece)
        print(len(packed), end=" ")
    packed += made.flush()
    print(len(data), level, len(packed), zlib.crc32(packed), bz2.decompress(packed + packed[:3] + packed) == data)
    for is_broken in (False, True):
        if is_broken:
            broken = bytearray(packed)
            broken[numbers.randrange(min(len(broken), numbers.choice((20, 100, 10**6))))] ^= 1 << numbers.randrange(8)
            # This bit is for blocks of old versions, which stop the program.
            if len(broken) > 14:
                broken[14] &= 127
            packed = bytes(broken)
        reader = bz2.BZ2Decompressor()
        try:
            for piece in pieces(packed + b"more"):
                while True:
                    part = reader.decompress(piece, numbers.choice((-1, 0, 1, 300, 5000, 10**6)))
                    print(len(part), zlib.crc32(part), reader.eof, reader.needs_input, reader.unused_data, end=" ")
                    piece = b""
                    if reader.needs_input or reader.eof or len(part) == 0:
                        break
                if reader.eof:
                    break
            print()
        except OSError as error:
            print(error)
