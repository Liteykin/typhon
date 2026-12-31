# The format in which CPython keeps the constants of its code. Reading turns it into a pickle, whose reader
# knows the types of the program and is safe with damaged data.
import pickle
from io import BufferedIOBase
from builtins.values import complex, memoryview, slice
from typing import Any, final

def RefuseLater(allowed: bool, text: str) -> None: ...
def StructWriteFloat(to: bytearray, at: int, size: int, is_little: int, value: float) -> int: ...

version = 6

# How deeply values can be inside of each other.
_DEEPEST = 2000
_PART = 1 << 16
# This bit of a kind says that the object has a number, by which it can come again.
_AGAIN = 0x80

def _add_four(out: bytearray, value: int) -> None:
    for shift in (0, 8, 16, 24):
        out.append(value >> shift & 0xFF)

@final
class _Writer:
    def __init__(self, version: int) -> None:
        self.out = bytearray()
        self.version = version
        self._depth = 0
        # Where each object starts that could come again, and the places where one did.
        self._places: dict[int, int] = {}
        self._sets: dict[int, list[tuple[Any, int]]] = {}
        self._texts: dict[str, int] = {}
        self._again: list[tuple[int, int]] = []

    def _sized(self, kind: bytes, size: int) -> None:
        if size > 0x7FFFFFFF:
            raise ValueError("unmarshallable object")
        self.out += kind
        self.out += size.to_bytes(4, "little")

    def _repeat(self, place: int) -> None:
        self.out.append(ord("r"))
        self._again.append((len(self.out), place))
        self.out += b"\0\0\0\0"

    # Whether an object that can change was there before. Then only its number is written.
    def _is_known(self, number: int) -> bool:
        if self.version < 3:
            return False
        if number in self._places:
            self._repeat(self._places[number])
            return True
        self._places[number] = len(self.out)
        return False

    # The same for a set, which has no `id` here.
    def _is_known_set(self, value: Any) -> bool:
        if self.version < 3:
            return False
        alike = self._sets.setdefault(len(value), [])
        for other, place in alike:
            if other is value:
                self._repeat(place)
                return True
        alike.append((value, len(self.out)))
        return False

    def _float(self, value: float) -> None:
        if self.version > 1:
            self.out += bytes(8)
            StructWriteFloat(self.out, len(self.out) - 8, 8, 1, value)
        else:
            text = b"%.17g" % value
            self.out.append(len(text))
            self.out += text

    def _int(self, value: int) -> None:
        if -0x80000000 <= value <= 0x7FFFFFFF:
            self.out.append(ord("i"))
            _add_four(self.out, value)
            return
        # Digits of 15 bits, and the sign is in their number.
        rest = abs(value)
        count = (rest.bit_length() + 14) // 15
        self.out.append(ord("l"))
        self.out += (count if value > 0 else -count).to_bytes(4, "little", signed=True)
        data = rest.to_bytes((count * 15 + 7) // 8, "little")
        for first in range(0, len(data), 15):
            part = int.from_bytes(data[first:first + 15], "little")
            for _ in range(min(8, count)):
                self.out += (part & 0x7FFF).to_bytes(2, "little")
                part >>= 15
            count -= 8

    def _text(self, value: str) -> None:
        if self.version >= 3:
            if value in self._texts:
                self._repeat(self._texts[value])
                return
            self._texts[value] = len(self.out)
        data = value.encode()
        if self.version >= 4 and value.isascii():
            if len(data) < 256:
                self.out.append(ord("z"))
                self.out.append(len(data))
            else:
                self._sized(b"a", len(data))
        else:
            self._sized(b"u", len(data))
        self.out += data

    def _bytes(self, value: bytes) -> None:
        self._sized(b"s", len(value))
        self.out += value

    def put(self, value: Any) -> None:
        self._depth += 1
        if self._depth > _DEEPEST:
            raise ValueError("object too deeply nested to marshal")
        self._put(value)
        self._depth -= 1

    def _put(self, value: Any) -> None:
        if value is None:
            self.out.append(ord("N"))
        elif value is ...:
            self.out.append(ord("."))
        elif value is StopIteration:
            self.out.append(ord("S"))
        elif type(value) is bool:
            self.out += b"T" if value else b"F"
        elif type(value) is int:
            self._int(int(value))
        elif type(value) is float:
            self.out += b"g" if self.version > 1 else b"f"
            self._float(float(value))
        elif type(value) is str:
            self._text(str(value))
        elif isinstance(value, complex):
            self.out += b"y" if self.version > 1 else b"x"
            self._float(value.real)
            self._float(value.imag)
        elif isinstance(value, bytes):
            self._bytes(value)
        elif isinstance(value, bytearray):
            self._bytes(bytes(value))
        elif isinstance(value, memoryview):
            self._bytes(value.tobytes())
        elif type(value) is tuple:
            if self.version >= 4 and len(value) < 256:
                self.out.append(ord(")"))
                self.out.append(len(value))
            else:
                self._sized(b"(", len(value))
            for item in value:
                self.put(item)
        elif isinstance(value, list) and type(value) is list:
            if not self._is_known(id(value)):
                self._sized(b"[", len(value))
                for item in value:
                    self.put(item)
        elif isinstance(value, dict) and type(value) is dict:
            if not self._is_known(id(value)):
                self.out.append(ord("{"))
                for key, item in value.items():
                    self.put(key)
                    self.put(item)
                self.out.append(ord("0"))
        elif type(value) is set:
            if not self._is_known_set(value):
                self._sized(b"<", len(value))
                for item in value:
                    self.put(item)
        elif type(value) is frozenset:
            self._sized(b">", len(value))
            for item in value:
                self.put(item)
        elif type(value) is frozendict and self.version >= 6:
            self.out.append(ord("}"))
            for key, item in value.items():
                self.put(key)
                self.put(item)
            self.out.append(ord("0"))
        elif type(value) is slice and self.version >= 5:
            self.out.append(ord(":"))
            self.put(value.start)
            self.put(value.stop)
            self.put(value.step)
        else:
            RefuseLater(type(value).__name__ not in ("array", "mmap"), "writing an `array` with `marshal`")
            raise ValueError("unmarshallable object")

    # Everything, with the numbers of what comes again.
    def finish(self) -> bytes:
        places = sorted({place for _, place in self._again})
        numbers = {place: number for number, place in enumerate(places)}
        for place in places:
            self.out[place] |= _AGAIN
        for at, place in self._again:
            self.out[at:at + 4] = numbers[place].to_bytes(4, "little")
        return bytes(self.out)

def dumps[T](value: T, version: int = version, /, *, allow_code: bool = True) -> bytes:
    writer = _Writer(version)
    writer.put(value)
    return writer.finish()

def dump[T](value: T, file: BufferedIOBase, version: int = version, /, *, allow_code: bool = True) -> None:
    file.write(dumps(value, version))

@final
class _Reader:
    def __init__(self, data: bytes, allow_code: bool) -> None:
        self.data = data
        self.at = 0
        # The pickle, which gives each object with a number the same number.
        self.out = bytearray(b"\x80\x05")
        self._allow_code = allow_code
        self._depth = 0
        self._is_there: list[bool] = []

    def _byte(self) -> int:
        if self.at == len(self.data):
            raise EOFError("EOF read where not expected")
        self.at += 1
        return self.data[self.at - 1]

    def _take(self, size: int) -> bytes:
        if size > len(self.data) - self.at:
            raise EOFError("marshal data too short")
        self.at += size
        return self.data[self.at - size:self.at]

    def _long(self) -> int:
        if len(self.data) - self.at < 4:
            raise EOFError("marshal data too short")
        value = 0
        for shift in (0, 8, 16, 24):
            value |= self.data[self.at] << shift
            self.at += 1
        return value - (value >> 31 << 32)

    def _size(self, name: str) -> int:
        size = self._long()
        if size < 0:
            raise ValueError(f"bad marshal data ({name} size out of range)")
        return size

    def _sized(self, kind: bytes, data: bytes) -> None:
        self.out += kind
        self.out += len(data).to_bytes(4, "little")
        self.out += data

    def _digits(self) -> None:
        size = self._long()
        if size == -0x80000000:
            raise ValueError("bad marshal data (long size out of range)")
        digits = self._take(abs(size) * 2)
        if digits and not (digits[-1] or digits[-2]):
            raise ValueError("bad marshal data (unnormalized long data)")
        if digits and max(digits[1::2]) > 0x7F:
            raise ValueError("bad marshal data (digit out of range in long)")
        data = bytearray()
        for first in range(0, len(digits), 16):
            part = 0
            for at in range(min(first + 16, len(digits)) - 2, first - 1, -2):
                part = part << 15 | digits[at] | digits[at + 1] << 8
            data += part.to_bytes(15, "little")
        value = int.from_bytes(data, "little")
        self._sized(b"\x8b", (value if size > 0 else -value).to_bytes(len(data) + 1, "little", signed=True))

    def _text(self, size: int, is_latin: bool) -> None:
        data = self._take(size)
        text = data.decode("latin-1" if is_latin else "utf-8")
        self._sized(b"X", text.encode())

    # As many values as are said to be there.
    def _items(self, count: int, name: str) -> None:
        for _ in range(count):
            if not self.value():
                raise TypeError(f"NULL object in marshal data for {name}")

    # Keys and values, up to something that is no value.
    def _pairs(self) -> None:
        while self.value():
            if not self.value():
                self.out.append(ord("0"))
                break

    # Gives the last value its number.
    def _note(self, number: int) -> None:
        if number >= 0:
            self.out.append(ord("r"))
            self.out += number.to_bytes(4, "little")
            self._is_there[number] = True

    # One value. It is false for the sign that ends a dictionary.
    def value(self) -> bool:
        if self.at == len(self.data):
            raise EOFError("EOF read where object expected")
        first = self._byte()
        self._depth += 1
        if self._depth > _DEEPEST:
            raise ValueError("recursion limit exceeded")
        kind, number = first & 0x7F, -1
        if first & _AGAIN and kind not in b"0NTFS.r":
            number = len(self._is_there)
            self._is_there.append(False)
        if kind not in b"[{<":
            is_there = self._put(kind)
            self._note(number)
            self._depth -= 1
            return is_there
        # These can be inside of themselves, so they get their number first.
        count = 0 if kind == 0x7B else self._size("list" if kind == 0x5B else "set")
        self.out += b"]" if kind == 0x5B else b"}" if kind == 0x7B else b"\x8f"
        self._note(number)
        self.out.append(ord("("))
        if kind == 0x5B:
            self._items(count, "list")
        elif kind == 0x7B:
            self._pairs()
        else:
            self._items(count, "set")
        self.out += b"e" if kind == 0x5B else b"u" if kind == 0x7B else b"\x90"
        self._depth -= 1
        return True

    def _put(self, kind: int) -> bool:
        match chr(kind):
            case "0":
                return False
            case "N":
                self.out.append(ord("N"))
            case "T":
                self.out.append(0x88)
            case "F":
                self.out.append(0x89)
            case "i":
                self.out.append(ord("J"))
                _add_four(self.out, self._long())
            case "I":
                self._sized(b"\x8b", self._take(8))
            case "l":
                self._digits()
            case "g":
                self.out.append(ord("G"))
                self.out += self._take(8)[::-1]
            case "f":
                value = float(self._take(self._byte()).decode())
                self.out.append(ord("G"))
                self.out += bytes(8)
                StructWriteFloat(self.out, len(self.out) - 8, 8, 0, value)
            case "s":
                self._sized(b"B", self._take(self._size("bytes object")))
            case "u" | "t":
                self._text(self._size("string"), False)
            case "a" | "A":
                self._text(self._size("string"), True)
            case "z" | "Z":
                self._text(self._byte(), True)
            case ")" | "(":
                count = self._byte() if kind == 0x29 else self._size("tuple")
                self.out.append(ord("("))
                self._items(count, "tuple")
                self.out.append(ord("t"))
            case ">":
                count = self._size("set")
                self.out.append(ord("("))
                self._items(count, "set")
                self.out.append(0x91)
            case "r":
                number = self._long()
                if not 0 <= number < len(self._is_there):
                    raise ValueError("bad marshal data (invalid reference)")
                RefuseLater(self._is_there[number], "a tuple in `marshal` data that has itself inside")
                self.out.append(ord("j"))
                self.out += number.to_bytes(4, "little")
            case "c":
                if not self._allow_code:
                    raise ValueError("unmarshalling code objects is disallowed")
                RefuseLater(False, "compiled code in `marshal` data")
            case "." | "S" | "x" | "y" | ":" | "}":
                RefuseLater(False, "`...`, a complex number, a slice or a `frozendict` in `marshal` data")
            case _:
                raise ValueError("bad marshal data (unknown type code)")
        return True

    def finish(self) -> bytes:
        if not self.value():
            raise TypeError("NULL object in marshal data for object")
        self.out.append(ord("."))
        return bytes(self.out)

def loads[T = Any](data: bytes | bytearray, /, *, allow_code: bool = True) -> T:
    return pickle.loads(_Reader(data if isinstance(data, bytes) else bytes(data), allow_code).finish())

def load[T = Any](file: BufferedIOBase, /, *, allow_code: bool = True) -> T:
    data = file.read(_PART)
    while True:
        reader = _Reader(data, allow_code)
        try:
            found = reader.finish()
            break
        except EOFError:
            more = file.read(len(data) + _PART)
            if not more:
                raise
            data += more
    # What comes after it is for somebody else.
    if reader.at < len(data):
        RefuseLater(file.seekable(), "`marshal.load` from a pipe with something after the value")
        file.seek(reader.at - len(data), 1)
    return pickle.loads(found)
