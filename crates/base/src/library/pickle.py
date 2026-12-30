# Later: Pickler Unpickler PickleBuffer whichmodule dump(buffer_callback) dumps(buffer_callback) load(encoding) load(errors) load(buffers) loads(encoding) loads(errors) loads(buffers)
# The runtime walks through the value or the bytes, and the compiler says which types there are.
from io import BufferedIOBase
from typing import Any

def RefuseLater(allowed: bool, text: str) -> None: ...
def PickleWrite[T](x: list[T], protocol: int, types: str) -> bytes: ...
def PickleRead[T](data: bytes, into: list[T], types: str) -> str: ...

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
    return PickleWrite([obj], _version(protocol), "")

def dump[T](obj: T, file: BufferedIOBase, protocol: int | None = None, *, fix_imports: bool = True) -> None:
    file.write(PickleWrite([obj], _version(protocol), ""))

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
    _size(PickleRead(data if isinstance(data, bytes) else bytes(data), into, ""))
    return into.pop()

def load[T = Any](file: BufferedIOBase, *, fix_imports: bool = True) -> T:
    into: list[T] = []
    data = file.read(_PART)
    answer = PickleRead(data, into, "")
    while answer[0] in "ET":
        more = file.read(len(data) + _PART)
        if not more:
            break
        data += more
        answer = PickleRead(data, into, "")
    # What comes after it is for somebody else.
    size = _size(answer)
    if size < len(data):
        RefuseLater(file.seekable(), "`pickle.load` from a pipe with more than one pickle")
        file.seek(size - len(data), 1)
    return into.pop()
