# Later: PickleBuffer.__buffer__ whichmodule Pickler.bin Pickler.dispatch_table Pickler.fast Pickler.memo Unpickler.memo dump(buffer_callback) dumps(buffer_callback) load(encoding) load(errors) load(buffers) loads(encoding) loads(errors) loads(buffers) Pickler(buffer_callback) Unpickler(encoding) Unpickler(errors) Unpickler(buffers)
# The runtime walks through the value or the bytes, and the compiler says which types there are.
from io import BufferedIOBase
from builtins.values import memoryview  # if PickleBuffer
from typing import Any, final

def RefuseLater(allowed: bool, text: str) -> None: ...
def PickleWrite[T](x: list[T], protocol: int, memo: int, types: str) -> bytes: ...
def PickleRead[T](data: bytes, into: list[T], memo: int, types: str) -> str: ...
def PickleStarts() -> int: ...
def PickleEnds(memo: int) -> None: ...

HIGHEST_PROTOCOL: int = 5
DEFAULT_PROTOCOL: int = 5
format_version: str = "5.0"
compatible_formats: list[str] = ["1.0", "1.1", "1.2", "1.3", "2.0", "3.0", "4.0", "5.0"]

# How much of a file is read at once.
_PART: int = 65536

class PickleError(Exception):
    __module__ = "_pickle"

class PicklingError(PickleError):
    __module__ = "_pickle"

class UnpicklingError(PickleError):
    __module__ = "_pickle"

def _version(protocol: int | None) -> int:
    if protocol is None:
        return DEFAULT_PROTOCOL
    if protocol < 0:
        return HIGHEST_PROTOCOL
    if protocol > HIGHEST_PROTOCOL:
        raise ValueError(f"pickle protocol must be <= {HIGHEST_PROTOCOL}")
    RefuseLater(protocol >= 2, "writing a pickle in protocol 0 or 1")
    return protocol

def dumps[T](obj: T, protocol: int | None = None, *, fix_imports: bool = True) -> bytes:
    return PickleWrite([obj], _version(protocol), 0, "")

def dump[T](obj: T, file: BufferedIOBase, protocol: int | None = None, *, fix_imports: bool = True) -> None:
    file.write(PickleWrite([obj], _version(protocol), 0, ""))

# How many bytes a pickle took, from what the runtime says about it.
def _size(answer: str) -> int:
    kind, rest = answer[0], answer[1:]
    if kind == "E":
        raise EOFError("Ran out of input")
    if kind == "T":
        raise UnpicklingError("pickle data was truncated")
    if kind == "U":
        raise UnpicklingError(rest)
    if kind == "V":
        raise ValueError(rest)
    return int(rest)

def loads[T = Any](data: bytes | bytearray, /, *, fix_imports: bool = True) -> T:
    into: list[T] = []
    _size(PickleRead(data if isinstance(data, bytes) else bytes(data), into, 0, ""))
    return into.pop()

def load[T = Any](file: BufferedIOBase, *, fix_imports: bool = True) -> T:
    return _load(file, 0)

def _load[T](file: BufferedIOBase, memo: int) -> T:
    into: list[T] = []
    data = file.read(_PART)
    answer = PickleRead(data, into, memo, "")
    while answer[0] in "ET":
        more = file.read(len(data) + _PART)
        if not more:
            break
        data += more
        answer = PickleRead(data, into, memo, "")
    # What comes after it is for somebody else.
    size = _size(answer)
    if size < len(data):
        RefuseLater(file.seekable(), "`pickle.load` from a pipe with more than one pickle")
        file.seek(size - len(data), 1)
    return into.pop()

# What one pickle can use of an earlier one.
@final
class _Memo:
    def __init__(self) -> None:
        self.number = PickleStarts()

    def __del__(self) -> None:
        PickleEnds(self.number)

@final
class Pickler:
    __module__ = "_pickle"

    def __init__(self, file: BufferedIOBase, protocol: int | None = None, fix_imports: bool = True) -> None:
        self._protocol = _version(protocol)
        self._file = file
        self._memo = _Memo()

    def dump[T](self, obj: T, /) -> None:
        self._file.write(PickleWrite([obj], self._protocol, self._memo.number, ""))

    def clear_memo(self) -> None:
        self._memo = _Memo()

@final
class Unpickler:
    __module__ = "_pickle"

    def __init__(self, file: BufferedIOBase, *, fix_imports: bool = True) -> None:
        self._file = file
        self._memo = _Memo()

    def load[T = Any](self) -> T:
        return _load(self._file, self._memo.number)

# Bytes that somebody can send without a copy, next to a pickle.
@final
class PickleBuffer:
    def __init__(self, object: bytes | bytearray | memoryview) -> None:
        self._view = memoryview(object)
        self._is_released = False

    def raw(self) -> memoryview:
        if self._is_released:
            raise ValueError("operation forbidden on released PickleBuffer object")
        if not self._view.c_contiguous:
            raise BufferError("cannot extract raw buffer from non-contiguous buffer")
        return self._view.cast("B")

    def release(self) -> None:
        if not self._is_released:
            self._view.release()
            self._is_released = True

# The operations in a pickle.
ADDITEMS = b"\x90"
APPEND = b"a"
APPENDS = b"e"
BINBYTES = b"B"
BINBYTES8 = b"\x8e"
BINFLOAT = b"G"
BINGET = b"h"
BININT = b"J"
BININT1 = b"K"
BININT2 = b"M"
BINPERSID = b"Q"
BINPUT = b"q"
BINSTRING = b"T"
BINUNICODE = b"X"
BINUNICODE8 = b"\x8d"
BUILD = b"b"
BYTEARRAY8 = b"\x96"
DICT = b"d"
DUP = b"2"
EMPTY_DICT = b"}"
EMPTY_LIST = b"]"
EMPTY_SET = b"\x8f"
EMPTY_TUPLE = b")"
EXT1 = b"\x82"
EXT2 = b"\x83"
EXT4 = b"\x84"
FALSE = b"I00\n"
FLOAT = b"F"
FRAME = b"\x95"
FROZENSET = b"\x91"
GET = b"g"
GLOBAL = b"c"
INST = b"i"
INT = b"I"
LIST = b"l"
LONG = b"L"
LONG1 = b"\x8a"
LONG4 = b"\x8b"
LONG_BINGET = b"j"
LONG_BINPUT = b"r"
MARK = b"("
MEMOIZE = b"\x94"
NEWFALSE = b"\x89"
NEWOBJ = b"\x81"
NEWOBJ_EX = b"\x92"
NEWTRUE = b"\x88"
NEXT_BUFFER = b"\x97"
NONE = b"N"
OBJ = b"o"
PERSID = b"P"
POP = b"0"
POP_MARK = b"1"
PROTO = b"\x80"
PUT = b"p"
READONLY_BUFFER = b"\x98"
REDUCE = b"R"
SETITEM = b"s"
SETITEMS = b"u"
SHORT_BINBYTES = b"C"
SHORT_BINSTRING = b"U"
SHORT_BINUNICODE = b"\x8c"
STACK_GLOBAL = b"\x93"
STOP = b"."
STRING = b"S"
TRUE = b"I01\n"
TUPLE = b"t"
TUPLE1 = b"\x85"
TUPLE2 = b"\x86"
TUPLE3 = b"\x87"
UNICODE = b"V"
