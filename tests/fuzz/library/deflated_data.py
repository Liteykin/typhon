import sys
import zlib
from random import Random

numbers = Random(int(sys.argv[1]))
SIZES = (0, 1, 2, 3, 10, 100, 300, 1000, 5000, 40000)


def some_data(size: int) -> bytes:
    kind = numbers.randrange(6)
    if kind == 0:
        return numbers.randbytes(size)
    data = bytearray()
    alphabet = numbers.randbytes(numbers.randrange(1, 30))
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


def shown(error: zlib.error) -> str:
    """The C library of macOS has a text of its own for some of these."""
    return "a wrong code" if "invalid literal/length" in str(error) or "distance" in str(error) else str(error)


def pieces(data: bytes) -> list[bytes]:
    result, at = [b""], 0
    while at < len(data):
        size = numbers.choice((1, 7, 100, 3000, 100000))
        result.append(data[at : at + size])
        at += size
    return result


def decompressed(data: bytes, wbits: int, dictionary: bytes | None) -> None:
    whole = zlib.decompressobj(wbits) if dictionary is None else zlib.decompressobj(wbits, dictionary)
    sizes: list[int] = []
    total = b""
    try:
        for piece in pieces(data):
            limit = numbers.choice((0, 0, 1, 5, 300, 5000))
            if whole.eof:
                break
            part = whole.decompress(whole.unconsumed_tail + piece, limit)
            total += part
            sizes += [len(part), len(whole.unconsumed_tail)]
        total += whole.flush()
    except zlib.error as error:
        print(shown(error), end=" ")
    print(zlib.crc32(total), len(total), whole.eof, len(whole.unused_data), zlib.crc32(repr(sizes).encode()))


for _ in range(25):
    data = some_data(numbers.choice(SIZES))
    level, strategy, memory = numbers.randrange(-1, 10) or 1, numbers.randrange(5), numbers.randrange(1, 10)
    bits = numbers.choice((15, 15, 31, -15, 9, -9, 10, 28))
    dictionary = some_data(numbers.choice(SIZES)) if bits < 16 and numbers.random() < 0.3 else None
    print(len(data), level, bits, memory, strategy, dictionary is None, end=" ")
    if dictionary is None:
        made = zlib.compressobj(level, zlib.DEFLATED, bits, memory, strategy)
    else:
        made = zlib.compressobj(level, zlib.DEFLATED, bits, memory, strategy, dictionary)
    result = b""
    for piece in pieces(data):
        result += made.compress(piece)
        if numbers.random() < 0.2:
            result += made.flush(numbers.choice((zlib.Z_SYNC_FLUSH, zlib.Z_FULL_FLUSH, zlib.Z_PARTIAL_FLUSH, zlib.Z_BLOCK)))
        if numbers.random() < 0.1:
            made = made.copy()
    result += made.flush()
    print(len(result), zlib.crc32(result), zlib.adler32(data))
    around = bits if bits < 0 else numbers.choice((bits, bits | 15, 47, 32))
    decompressed(result + b"more" * numbers.randrange(2), around, dictionary)
    print(zlib.compress(data, level) == zlib.compress(data, level, 15), len(zlib.compress(data, level)))
    # Whether a distance is too far depends on the sizes of buffers if the window is smaller.
    if abs(bits) not in (15, 31):
        continue
    around = -15 if bits < 0 else 47
    broken = bytearray(result)
    for _ in range(4):
        broken[numbers.randrange(min(len(broken), numbers.choice((12, 100, 100000))))] ^= 1 << numbers.randrange(8)
        decompressed(bytes(broken), around, dictionary)
        try:
            print(zlib.crc32(zlib.decompress(broken[: numbers.randrange(len(broken) + 1)], around)))
        except zlib.error as error:
            print(shown(error))
