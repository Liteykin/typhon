# Later: Struct.iter_unpack Struct.pack Struct.pack_into Struct.unpack Struct.unpack_from
# The compiler reads every format that it knows and adds functions for it here, see `packed.rs`
# in `typhon-syntax`. These work with their parts, and the ones below stand for all other formats.
from typing import Iterator

def RefuseLater(allowed: bool, text: str) -> None: ...
def StructRead[B: (bytes, bytearray)](data: B, at: int, size: int, is_signed: int, is_little: int) -> int: ...
def StructReadFloat[B: (bytes, bytearray)](data: B, at: int, size: int, is_little: int) -> float: ...
def StructWrite(to: bytearray, at: int, size: int, is_little: int, value: int) -> None: ...
# Returns 0 if the number is too large for this size.
def StructWriteFloat(to: bytearray, at: int, size: int, is_little: int, value: float) -> int: ...

class error(Exception):
    __module__ = "struct"

class Struct:
    __module__ = "_struct"

    def __init__(self, format: str) -> None:
        _unknown_format()
        self._format = format
        self._size = 0

    @property
    def format(self) -> str:
        return self._format

    @property
    def size(self) -> int:
        return self._size

    def __repr__(self) -> str:
        return f"Struct({self._format!r})"

def _unknown_format() -> None:
    RefuseLater(False, "a format that is only known while the program runs is not supported yet")

def pack[T](format: str, /, *values: T) -> bytes:
    _unknown_format()
    return b""

def pack_into[T](format: str, buffer: bytearray, offset: int, /, *values: T) -> None:
    _unknown_format()

def unpack[B: (bytes, bytearray)](format: str, buffer: B, /) -> tuple[int, ...]:
    _unknown_format()
    return ()

def unpack_from[B: (bytes, bytearray)](format: str, /, buffer: B, offset: int = 0) -> tuple[int, ...]:
    _unknown_format()
    return ()

def iter_unpack[B: (bytes, bytearray)](format: str, buffer: B, /) -> Iterator[tuple[int, ...]]:
    _unknown_format()
    return iter([()])

def calcsize(format: str, /) -> int:
    _unknown_format()
    return 0

# These numbers can need more than 63 bits. Keeping the 64-bit literal out of the common path
# keeps callers from switching to wide ints when values fit in 64 bits.
def _high_bit(low: int) -> int:
    return low + 9223372036854775808

def _read_large[B: (bytes, bytearray)](data: B, at: int, is_little: int) -> int:
    value = StructRead(data, at, 8, 1, is_little)
    return value if value >= 0 else _high_bit(value & 9223372036854775807)

def _write_unsigned(to: bytearray, at: int, is_little: int, letter: str, value: int, clear: int) -> None:
    if not 0 <= value <= 18446744073709551615:
        if clear > 0:
            _clear(to, at, clear)
        _out_of_range(letter, "0", "18446744073709551615")
    high, low = value >> 32, value & 4294967295
    StructWrite(to, at, 4, is_little, low if is_little else high)
    StructWrite(to, at + 4, 4, is_little, high if is_little else low)

def _write_float(to: bytearray, at: int, size: int, is_little: int, value: float, clear: int) -> None:
    if StructWriteFloat(to, at, size, is_little, value) == 0:
        if clear > 0:
            _clear(to, at, clear)
        raise OverflowError(f"float too large to pack with {"f" if size == 4 else "e"} format")

def _write_char(to: bytearray, at: int, value: bytes, clear: int) -> None:
    if len(value) != 1:
        if clear > 0:
            _clear(to, at, clear)
        raise error("char format requires a bytes object of length 1")
    StructWrite(to, at, 1, 1, value[0])

# What is too long is cut off, and the rest is zero already.
def _write_text(to: bytearray, at: int, size: int, value: bytes | bytearray) -> None:
    all = value if isinstance(value, bytes) else bytes(value)
    count = min(len(all), size)
    to[at:at + count] = all[:count]

# The first byte says how long the text is.
def _read_counted[B: (bytes, bytearray)](data: B, at: int, size: int) -> bytes:
    return bytes(data[at + 1:at + 1 + min(StructRead(data, at, 1, 0, 1), size - 1)]) if size > 0 else b""

def _write_counted(to: bytearray, at: int, size: int, value: bytes | bytearray) -> None:
    if size > 0:
        _write_text(to, at + 1, size - 1, value)
        StructWrite(to, at, 1, 1, min(len(value), size - 1, 255))

def _clear(to: bytearray, at: int, size: int) -> None:
    while size >= 8:
        StructWrite(to, at, 8, 1, 0)
        at += 8
        size -= 8
    while size > 0:
        StructWrite(to, at, 1, 1, 0)
        at += 1
        size -= 1

def _out_of_range(letter: str, lowest: str, highest: str) -> None:
    raise error(f"'{letter}' format requires {lowest} <= number <= {highest}")

def _check_count(function: str, wanted: int, count: int) -> None:
    if count != wanted:
        raise error(f"{function} expected {wanted} items for packing (got {count})")

def _check_size(size: int, wanted: int) -> None:
    if size != wanted:
        raise error(f"unpack requires a buffer of {wanted} bytes")

def _check_rows(size: int, row: int) -> None:
    if row == 0:
        raise error("cannot iteratively unpack with a struct of length 0")
    if size % row != 0:
        raise error(f"iterative unpacking requires a buffer of a multiple of {row} bytes")

# Where something starts, if there is enough room for it.
def _start(length: int, offset: int, size: int, is_pack: bool) -> int:
    start = offset
    if offset < 0:
        if offset + size > 0:
            what = "no space to pack" if is_pack else "not enough data to unpack"
            raise error(f"{what} {size} bytes at offset {offset}")
        if offset + length < 0:
            raise error(f"offset {offset} out of range for {length}-byte buffer")
        start += length
    if length - start < size:
        name, what = ("pack_into", "packing") if is_pack else ("unpack_from", "unpacking")
        raise error(
            f"{name} requires a buffer of at least {size + start} bytes for {what} {size} bytes at offset {start}"
            f" (actual buffer size is {length})"
        )
    return start
