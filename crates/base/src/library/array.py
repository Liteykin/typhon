# Later: array.buffer_info
# Numbers or letters side by side, each in a fixed number of bytes.
from builtins.values import slice, _view_of
from io import BufferedIOBase
from typing import Iterable, Iterator, Literal, final

def StructRead[B: (bytes, bytearray)](data: B, at: int, size: int, is_signed: int, is_little: int) -> int: ...
def StructReadFloat[B: (bytes, bytearray)](data: B, at: int, size: int, is_little: int) -> float: ...
def StructWrite(to: bytearray, at: int, size: int, is_little: int, value: int) -> None: ...
def StructWriteFloat(to: bytearray, at: int, size: int, is_little: int, value: float) -> int: ...

def SysPlatform() -> str: ...

# How many views there are of the bytes, after a change by some.
def BytesViews(data: bytearray, by: int) -> int: ...

typecodes = ("b", "B", "u", "w", "h", "H", "i", "I", "l", "L", "q", "Q", "e", "f", "d", "Zf", "Zd")

_NAMES = {
    "b": "signed char", "B": "unsigned byte integer", "h": "signed short integer", "H": "unsigned short",
    "i": "signed integer", "I": "unsigned int",
}

# The bytes of a `long` in C.
_LONG = 4 if SysPlatform() == "win32" else 8

def _size_of(typecode: str) -> int:
    return 1 if typecode in "bB" else 2 if typecode in "hHe" else 4 if typecode in "iIfw" else _LONG if typecode in "lL" else 8

# Why an int doesn't fit.
def _refuse(typecode: str, value: int) -> None:
    if typecode in "qQ":
        is_negative = typecode == "Q" and value < 0
        raise OverflowError("can't convert negative int to unsigned" if is_negative else "int too big to convert")
    if typecode in "IL" and value < 0:
        raise OverflowError("can't convert negative value to unsigned int")
    most = 1 << 8 * _LONG - 1
    if typecode in "IL" and value >= 2 * most:
        raise OverflowError("Python int too large to convert to C unsigned long")
    if typecode in "lL" or typecode != "I" and not -most <= value < most:
        raise OverflowError("Python int too large to convert to C long")
    # CPython reads these as a larger number first.
    if typecode == "b" and not -1 << 15 <= value < 1 << 15:
        typecode = "h"
    if typecode == "H" and not -1 << 31 <= value < 1 << 31:
        typecode = "i"
    raise OverflowError(f"{_NAMES[typecode]} is {'less than minimum' if value < 0 else 'greater than maximum'}")

# A float as it is with fewer digits.
def _rounded(value: float, size: int) -> float:
    if size == 2:
        # CPython also rounds twice.
        value = _rounded(value, 4)
    room = bytearray(size)
    if StructWriteFloat(room, 0, size, 1, value) == 0:
        if size == 2:
            raise OverflowError("float too large to pack with e format")
        return float("inf") if value > 0 else float("-inf")
    return StructReadFloat(room, 0, size, 1)

# The item that starts at a byte. An empty list says which type it has.
def _item_at(kind: list[int], data: bytearray, at: int, size: int, is_signed: int) -> int:
    value = StructRead(data, at, size, is_signed, 1)
    return value if value >= 0 or is_signed else value + (1 << 64)

def _item_at(kind: list[float], data: bytearray, at: int, size: int, is_signed: int) -> float:
    return StructReadFloat(data, at, size, 1)

def _item_at(kind: list[str], data: bytearray, at: int, size: int, is_signed: int) -> str:
    return chr(StructRead(data, at, size, 0, 1))

type _Ints = Literal["b", "B", "h", "H", "i", "I", "l", "L", "q", "Q"]
type _Floats = Literal["e", "f", "d"]

def _count_of(start: int, stop: int, step: int) -> int:
    return max((stop - start + step - (1 if step > 0 else -1)) // step, 0)

def _filled[T: (int, float, str)](new: array[T], items: Iterable[T]) -> array[T]:
    for value in items:
        new.append(value)
    return new

def _read[T: (int, float, str)](new: array[T], data: bytes) -> array[T]:
    new._read(data)
    return new

@final
class array[T: (int, float, str)]:
    def __init__(self, _kind: list[T], _data: bytearray, typecode: str) -> None:
        self.typecode = typecode
        self.itemsize = _size_of(typecode)
        self._kind = _kind
        self._data = _data
        # Room for one more.
        self._room = bytes(self.itemsize)
        bits = 8 * self.itemsize
        self._is_signed = 1 if typecode.islower() else 0
        self._low = -1 << bits - 1 if self._is_signed else 0
        self._high = (1 << (bits - 1 if self._is_signed else bits)) - 1

    # Fails while there is a view of the bytes, unless their number stays the same.
    def _can_change(self, change: int) -> None:
        if change and BytesViews(self._data, 0) > 0:
            raise BufferError("cannot resize an array that is exporting buffers")

    def _put(self, at: int, value: T) -> None:
        size = self.itemsize
        if isinstance(value, int):
            StructWrite(self._data, at, size, 1, value if value < 1 << 63 else value - (1 << 64))
        elif isinstance(value, float):
            StructWriteFloat(self._data, at, size, 1, value)
        else:
            StructWrite(self._data, at, size, 1, ord(value))

    def _fitting(self, value: T) -> T:
        if isinstance(value, int):
            if value < self._low or value > self._high:
                _refuse(self.typecode, value)
        elif isinstance(value, float):
            if self.itemsize < 8:
                return _rounded(value, self.itemsize)
        elif len(value) != 1:
            raise TypeError(f"array item must be a unicode character, not a string of length {len(value)}")
        return value

    def _alike(self, data: bytearray) -> "array[T]":
        return array(_kind=self._kind, _data=data, typecode=self.typecode)

    def _at(self, place: int) -> T:
        size = self.itemsize
        return _item_at(self._kind, self._data, place * size, size, self._is_signed)

    # `bytes` and `bytearray` ask for it in `_bytes_of_buffer` and `_bytearray_of_buffer`.
    def __buffer__(self, flags: int, /) -> memoryview:
        return _view_of(self._data, self.typecode, self.itemsize)

    def __repr__(self) -> str:
        if not self._data:
            return f"array({self.typecode!r})"
        if self.typecode == "w":
            return f"array('w', {self.tounicode()!r})"
        return f"array({self.typecode!r}, {self.tolist()!r})"

    def __len__(self) -> int:
        return len(self._data) // self.itemsize

    def __iter__(self) -> Iterator[T]:
        place = 0
        while place < len(self):
            yield self._at(place)
            place += 1

    def __contains__(self, value: T) -> bool:
        for place in range(len(self)):
            if self._at(place) == value:
                return True
        return False

    # The bytes of a part.
    def _part(self, key: slice) -> bytearray:
        start, stop, step = key.indices(len(self))
        size = self.itemsize
        if step == 1:
            return self._data[start * size:max(start, stop) * size]
        part = bytearray()
        for place in range(start, stop, step):
            part += self._data[place * size:(place + 1) * size]
        return part

    def __getitem__(self, key: int) -> T:
        size = len(self)
        if key >= size or key < -size:
            raise IndexError("array index out of range")
        return self._at(key + size if key < 0 else key)

    def __getitem__(self, key: slice) -> "array[T]":
        return self._alike(self._part(key))

    def __setitem__(self, key: int, value: T) -> None:
        size = len(self)
        if key >= size or key < -size:
            raise IndexError("array assignment index out of range")
        self._put((key + size if key < 0 else key) * self.itemsize, self._fitting(value))

    def __setitem__(self, key: slice, value: "array[T]") -> None:
        if value.typecode != self.typecode:
            raise TypeError("bad argument type for built-in operation")
        new = value._data[:]
        if not new:
            del self[key]
            return
        start, stop, step = key.indices(len(self))
        size = self.itemsize
        if step == 1:
            stop = max(start, stop)
            self._can_change(len(new) - (stop - start) * size)
            self._data[start * size:stop * size] = new
            return
        count = _count_of(start, stop, step)
        if count != len(value):
            raise ValueError(f"attempt to assign array of size {len(value)} to extended slice of size {count}")
        at = 0
        for place in range(start, stop, step):
            self._data[place * size:(place + 1) * size] = new[at:at + size]
            at += size

    def __delitem__(self, key: int) -> None:
        size = len(self)
        if key >= size or key < -size:
            raise IndexError("array assignment index out of range")
        self._can_change(1)
        place = key + size if key < 0 else key
        del self._data[place * self.itemsize:(place + 1) * self.itemsize]

    def __delitem__(self, key: slice) -> None:
        start, stop, step = key.indices(len(self))
        count = _count_of(start, stop, step)
        if count == 0:
            return
        self._can_change(1)
        size = self.itemsize
        if step == 1:
            del self._data[start * size:stop * size]
            return
        if step < 0:
            start, step = start + (count - 1) * step, -step
        kept, end = bytearray(), 0
        for place in range(start, start + count * step, step):
            kept += self._data[end:place * size]
            end = (place + 1) * size
        kept += self._data[end:]
        self._data[:] = kept

    def __eq__(self, other: "array[T]") -> bool:
        if len(self) != len(other):
            return False
        for place in range(len(self)):
            if self._at(place) != other._at(place):
                return False
        return True

    def __lt__(self, other: "array[T]") -> bool:
        for place in range(min(len(self), len(other))):
            one, two = self._at(place), other._at(place)
            if one != two:
                return one < two
        return len(self) < len(other)

    def __le__(self, other: "array[T]") -> bool:
        for place in range(min(len(self), len(other))):
            one, two = self._at(place), other._at(place)
            if one != two:
                return one <= two
        return len(self) <= len(other)

    def __add__(self, other: "array[T]") -> "array[T]":
        if other.typecode != self.typecode:
            raise TypeError("bad argument type for built-in operation")
        return self._alike(self._data + other._data)

    def __iadd__(self, other: "array[T]") -> "array[T]":
        self.extend(other)
        return self

    def __mul__(self, value: int) -> "array[T]":
        return self._alike(self._data * value)

    def __rmul__(self, value: int) -> "array[T]":
        return self._alike(self._data * value)

    def __imul__(self, value: int) -> "array[T]":
        if self._data:
            self._can_change(max(value, 0) - 1)
        self._data *= value
        return self

    def append(self, v: T, /) -> None:
        value = self._fitting(v)
        self._can_change(1)
        at = len(self._data)
        self._data.extend(self._room)
        self._put(at, value)

    def extend(self, bb: "array[T]", /) -> None:
        if bb.typecode != self.typecode:
            raise TypeError("can only extend with array of same kind")
        self._read(bytes(bb._data))

    def extend(self, bb: Iterable[T], /) -> None:
        for value in bb:
            self.append(value)

    def fromlist(self, list: list[T], /) -> None:
        self._can_change(len(list))
        new = self._alike(bytearray())
        for value in list:
            new.append(value)
        self._data += new._data

    def fromunicode(self, ustr: str, /) -> None:
        if self.typecode != "w":
            raise ValueError("fromunicode() may only be called on unicode type arrays ('u' or 'w')")
        self._read(ustr.encode("utf-32-le", "surrogatepass"))

    def tounicode(self) -> str:
        if self.typecode != "w":
            raise ValueError("tounicode() may only be called on unicode type arrays ('u' or 'w')")
        return "".join([str(value) for value in self])

    def insert(self, i: int, v: T, /) -> None:
        value = self._fitting(v)
        self._can_change(1)
        size = len(self)
        place = min(max(i + size, 0) if i < 0 else i, size) * self.itemsize
        self._data[place:place] = self._room
        self._put(place, value)

    def pop(self, i: int = -1, /) -> T:
        size = len(self)
        if size == 0:
            raise IndexError("pop from empty array")
        if i >= size or i < -size:
            raise IndexError("pop index out of range")
        value = self[i]
        del self[i]
        return value

    def remove(self, v: T, /) -> None:
        del self[self._place(v, 0, len(self), "remove")]

    def index(self, v: T, start: int = 0, stop: int = (1 << 63) - 1, /) -> int:
        return self._place(v, start, stop, "index")

    def _place(self, value: T, start: int, stop: int, method: str) -> int:
        size = len(self)
        first = max(start + size, 0) if start < 0 else start
        for place in range(first, min(stop + size if stop < 0 else stop, size)):
            if self._at(place) == value:
                return place
        raise ValueError(f"array.{method}(x): x not in array")

    def count(self, v: T, /) -> int:
        found = 0
        for place in range(len(self)):
            if self._at(place) == v:
                found += 1
        return found

    def reverse(self) -> None:
        self._data[:] = self._part(slice(None, None, -1))

    def clear(self) -> None:
        self._can_change(len(self._data))
        self._data.clear()

    def tolist(self) -> list[T]:
        return [self._at(place) for place in range(len(self))]

    def _copy(self) -> "array[T]":
        return self._alike(self._data[:])

    def tobytes(self) -> bytes:
        return bytes(self._data)

    def frombytes(self, buffer: bytes | bytearray, /) -> None:
        self._read(bytes(buffer))

    def _read(self, data: bytes) -> None:
        if len(data) % self.itemsize:
            raise ValueError("bytes length not a multiple of item size")
        self._can_change(len(data))
        self._data += data

    def tofile(self, f: BufferedIOBase, /) -> None:
        f.write(self.tobytes())

    def fromfile(self, f: BufferedIOBase, n: int, /) -> None:
        data = f.read(n * self.itemsize)
        self._read(data)
        if len(data) < n * self.itemsize:
            raise EOFError("read() didn't return enough bytes")

    def byteswap(self) -> None:
        size, old = self.itemsize, bytes(self._data)
        if size > 1:
            for at in range(size):
                self._data[at::size] = old[size - 1 - at::size]

def array(typecode: _Ints, initializer: bytes | bytearray, /) -> array[int]:
    kind: list[int] = []
    return _read(array(_kind=kind, _data=bytearray(), typecode=typecode), bytes(initializer))

def array(typecode: _Ints, initializer: Iterable[int] = (), /) -> array[int]:
    kind: list[int] = []
    return _filled(array(_kind=kind, _data=bytearray(), typecode=typecode), initializer)

def array(typecode: _Floats, initializer: bytes | bytearray, /) -> array[float]:
    kind: list[float] = []
    return _read(array(_kind=kind, _data=bytearray(), typecode=typecode), bytes(initializer))

def array(typecode: _Floats, initializer: Iterable[int], /) -> array[float]:
    kind: list[float] = []
    return _filled(array(_kind=kind, _data=bytearray(), typecode=typecode), [float(value) for value in initializer])

def array(typecode: _Floats, initializer: Iterable[float] = (), /) -> array[float]:
    kind: list[float] = []
    return _filled(array(_kind=kind, _data=bytearray(), typecode=typecode), initializer)

def array(typecode: Literal["w"], initializer: Iterable[str] = (), /) -> array[str]:
    kind: list[str] = []
    return _filled(array(_kind=kind, _data=bytearray(), typecode=typecode), initializer)

ArrayType = array
