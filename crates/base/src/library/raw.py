# Files that don't keep what they read and write, and those that do it for others. `io` has them.
from builtins.system import _call, _failure, _read_part, _write_part
from io import BufferedIOBase, BufferedRandom, BufferedReader, BufferedWriter, BytesIO, DEFAULT_BUFFER_SIZE, FileLends
from io import FileOpen, IOBase, RefuseLater, UnsupportedOperation, _BufferedFile, _nameless
from io import _put
from io import _put_in_view
from typing import Callable, Iterable, StrPath

def LastFailure() -> int: ...
def SystemSeek(file: int, offset: int, whence: int) -> int: ...

# A file with bytes that it doesn't keep. Programs write their own ones too.
class RawIOBase(IOBase):
    def __iter__(self) -> "RawIOBase":
        self._check()
        return self

    def __next__(self) -> bytes:
        line = self.readline()
        if not line:
            raise StopIteration
        return line

    def read(self, size: int = -1, /) -> bytes:
        if size < 0:
            return self.readall()
        buffer = bytearray(size)
        count = self.readinto(buffer)
        if count is None:
            RefuseLater(False, "reading from a file that has nothing yet is not supported yet")
            return b""
        if not 0 <= count <= size:
            raise ValueError(f"readinto returned {count} outside buffer size {size}")
        return bytes(buffer[:count])

    def readall(self) -> bytes:
        parts = bytearray()
        while data := self.read(DEFAULT_BUFFER_SIZE):
            parts.extend(data)
        return bytes(parts)

    def readinto(self, buffer: bytearray, /) -> int | None:
        raise NotImplementedError

    def readline(self, size: int | None = -1, /) -> bytes:
        self._check()
        limit = -1 if size is None else size
        line = bytearray()
        while limit < 0 or len(line) < limit:
            data = self.read(1)
            line.extend(data)
            if not data or data == b"\n":
                break
        return bytes(line)

    def readlines(self, hint: int | None = -1, /) -> list[bytes]:
        limit = -1 if hint is None else hint
        lines: list[bytes] = []
        size = 0
        while line := self.readline():
            lines.append(line)
            size += len(line)
            if 0 < limit <= size:
                break
        return lines

    def write(self, data: bytes, /) -> int | None:
        raise NotImplementedError

    def writelines(self, lines: Iterable[bytes], /) -> None:
        self._check()
        for line in lines:
            self.write(line)

class FileIO(RawIOBase):
    __module__ = "_io"

    def __init__(
        self, file: StrPath | int, mode: str = "r", closefd: bool = True,
        opener: Callable[[str, int], int] | None = None
    ) -> None:
        kind = mode.replace("b", "", 1)
        for letter in kind:
            if letter not in "rwax+":
                raise ValueError(f"invalid mode: {mode}")
        if len(kind) != 1 + kind.count("+") or kind.count("+") > 1 or kind == "+":
            raise ValueError("Must have exactly one of create/read/write/append mode and at most one plus")
        RefuseLater(opener is None, "`opener` is not supported yet")
        self.name = file
        self.closefd = closefd
        self._kind = kind.replace("+", "")
        self._is_both = "+" in kind
        # This one has the number and closes it, but nothing is read from it or written to it.
        if isinstance(file, int):
            self._file = BufferedRandom(-1, f"\0{file}", mode)
            self._file._number = FileOpen(self._file, f"\0{file}", kind)
            if not closefd:
                FileLends(self._file)
        else:
            if not closefd:
                raise ValueError("Cannot use closefd=False with file name")
            self._file = BufferedRandom(-1, file, mode)
            self._file._number = FileOpen(self._file, file, kind)

    def __repr__(self) -> str:
        if self._number < 0:
            return "<_io.FileIO [closed]>"
        return f"<_io.FileIO name={self.name!r} mode={self.mode!r} closefd={self.closefd}>"

    @property
    def mode(self) -> str:
        if self._is_both:
            return "rb+" if self._kind == "r" else self._kind + "b+"
        return self._kind + "b"

    def fileno(self) -> int:
        if self._number < 0:
            raise ValueError("I/O operation on closed file")
        return self._file.fileno()

    def _reads(self) -> int:
        file = self.fileno()
        if self._kind != "r" and not self._is_both:
            raise UnsupportedOperation("File not open for reading")
        return file

    def _writes(self) -> int:
        file = self.fileno()
        if self._kind == "r" and not self._is_both:
            raise UnsupportedOperation("File not open for writing")
        return file

    def read(self, size: int | None = -1, /) -> bytes:
        file = self._reads()
        if size is None or size < 0:
            return self.readall()
        return _read_part(file, size)

    def readall(self) -> bytes:
        file = self._reads()
        parts = bytearray()
        while data := _read_part(file, DEFAULT_BUFFER_SIZE):
            parts.extend(data)
        return bytes(parts)

    def readinto(self, buffer: bytearray, /) -> int:
        return _put(_read_part(self._reads(), len(buffer)), buffer)

    def readinto(self, buffer: memoryview, /) -> int:
        return _put_in_view(_read_part(self._reads(), len(buffer)), buffer)

    def write(self, data: bytes | bytearray, /) -> int:
        return _write_part(self._writes(), bytes(data))

    def write(self, data: memoryview, /) -> int:
        return _write_part(self._writes(), bytes(data))

    def seek(self, offset: int, whence: int = 0, /) -> int:
        place = SystemSeek(self.fileno(), offset, whence)
        if place < 0:
            raise _failure(LastFailure())
        return place

    def truncate(self, size: int | None = None, /) -> int:
        file = self._writes()
        end = self.tell() if size is None else size
        _call(17, file, end)
        return end

    def isatty(self) -> bool:
        self.fileno()
        return self._file.isatty()

    def readable(self) -> bool:
        self.fileno()
        return self._kind == "r" or self._is_both

    def writable(self) -> bool:
        self.fileno()
        return self._kind != "r" or self._is_both

    def seekable(self) -> bool:
        return SystemSeek(self.fileno(), 0, 1) >= 0

    def close(self) -> None:
        self._number = -1
        self._file.close()

# What `open(..., buffering=0)` is in a program.
def _open_raw(
    file: StrPath | int, mode: str = "r", buffering: int = 0, encoding: str | None = None, errors: str | None = None,
    newline: str | None = None, closefd: bool = True, opener: Callable[[str, int], int] | None = None
) -> FileIO:
    if "b" not in mode:
        raise ValueError("can't have unbuffered text I/O")
    for given, what in ((encoding, "an encoding"), (errors, "an errors"), (newline, "a newline")):
        if given is not None:
            raise ValueError(f"binary mode doesn't take {what} argument")
    return FileIO(file, mode, closefd, opener)

def _buffered_reader(raw: RawIOBase | BufferedIOBase, buffer_size: int = DEFAULT_BUFFER_SIZE) -> BufferedReader:
    if not raw.readable():
        raise UnsupportedOperation("File or stream is not readable.")
    if buffer_size <= 0:
        raise ValueError("buffer size must be strictly positive")
    return _ReaderOver(raw, buffer_size)

def _buffered_writer(raw: RawIOBase | BufferedIOBase, buffer_size: int = DEFAULT_BUFFER_SIZE) -> BufferedWriter:
    if not raw.writable():
        raise UnsupportedOperation("File or stream is not writable.")
    if buffer_size <= 0:
        raise ValueError("buffer size must be strictly positive")
    return _WriterOver(raw, buffer_size)

def _name_of(raw: RawIOBase | BufferedIOBase) -> str | None:
    if isinstance(raw, FileIO):
        return str(raw.name)
    return raw.name if isinstance(raw, _BufferedFile) else None

class _ReaderOver(BufferedReader):
    __module__ = "_io"

    def __init__(self, raw: RawIOBase | BufferedIOBase, size: int) -> None:
        super().__init__(1099511627776, "", "rb")
        self._raw = raw
        self._size = size
        self._data = b""
        self._at = 0
        self._is_detached = False

    def __repr__(self) -> str:
        name = _name_of(self._raw)
        return "<_io.BufferedReader>" if name is None else f"<_io.BufferedReader name={name!r}>"

    @property
    def name(self) -> str:
        name = _name_of(self._raw)
        if name is None:
            raise _nameless(self._raw)
        return name

    @property
    def raw(self) -> RawIOBase | BufferedIOBase:
        return self._raw

    @property
    def closed(self) -> bool:
        if self._is_detached:
            raise ValueError("raw stream has been detached")
        return self._raw.closed

    def _open(self, what: str = "I/O operation on") -> None:
        if self.closed:
            raise ValueError(f"{what} closed file")

    def _more(self) -> bool:
        self._data = self._raw.read(self._size)
        self._at = 0
        return len(self._data) > 0

    def _take(self, size: int) -> bytes:
        data = self._data[self._at:self._at + size]
        self._at += len(data)
        return data

    def read(self, size: int | None = -1) -> bytes:
        self._open("read of")
        if size is None or size == -1:
            rest = self._take(len(self._data))
            return rest + self._raw.read()
        if size < 0:
            raise ValueError("read length must be non-negative or -1")
        parts = bytearray(self._take(size))
        while len(parts) < size and self._more():
            parts.extend(self._take(size - len(parts)))
        return bytes(parts)

    def readline(self, size: int | None = -1) -> bytes:
        self._open("readline of")
        limit = -1 if size is None else size
        line = bytearray()
        while limit < 0 or len(line) < limit:
            if self._at == len(self._data) and not self._more():
                break
            end = self._data.find(b"\n", self._at) + 1 or len(self._data)
            if limit >= 0:
                end = min(end, self._at + limit - len(line))
            line.extend(self._take(end - self._at))
            if line.endswith(b"\n"):
                break
        return bytes(line)

    def peek(self, size: int = 0, /) -> bytes:
        self._open("peek of")
        if self._at == len(self._data):
            self._more()
        return self._data[self._at:]

    def read1(self, size: int = -1, /) -> bytes:
        self._open("read of")
        if size < 0:
            size = self._size
        if self._at == len(self._data) and size > 0:
            return self._raw.read(min(size, self._size))
        return self._take(size)

    def readable(self) -> bool:
        return self._raw.readable()

    def seekable(self) -> bool:
        return self._raw.seekable()

    def seek(self, target: int, whence: int = 0) -> int:
        self._open("seek of")
        if whence not in (0, 1, 2):
            raise ValueError(f"whence value {whence} unsupported")
        if not self._raw.seekable():
            raise UnsupportedOperation("File or stream is not seekable.")
        if whence == 1:
            target -= len(self._data) - self._at
        self._data = b""
        self._at = 0
        return self._raw.seek(target, whence)

    def tell(self) -> int:
        self._open()
        return self._raw.tell() - (len(self._data) - self._at)

    def truncate(self, pos: int | None = None, /) -> int:
        self._open("truncate of")
        raise UnsupportedOperation("truncate")

    def flush(self) -> None:
        self._open("flush of")

    def fileno(self) -> int:
        return self._raw.fileno()

    def isatty(self) -> bool:
        return self._raw.isatty()

    def close(self) -> None:
        if not self.closed:
            self._raw.close()

    def detach(self) -> RawIOBase | BufferedIOBase:
        self._open()
        self._is_detached = True
        return self._raw

class _WriterOver(BufferedWriter):
    __module__ = "_io"

    def __init__(self, raw: RawIOBase | BufferedIOBase, size: int) -> None:
        super().__init__(1099511627776, "", "wb")
        self._raw = raw
        self._size = size
        self._data = bytearray()
        self._is_detached = False

    def __repr__(self) -> str:
        name = _name_of(self._raw)
        return "<_io.BufferedWriter>" if name is None else f"<_io.BufferedWriter name={name!r}>"

    def __del__(self) -> None:
        if not self._is_detached:
            try:
                self.close()
            except Exception:
                pass

    @property
    def name(self) -> str:
        name = _name_of(self._raw)
        if name is None:
            raise _nameless(self._raw)
        return name

    @property
    def raw(self) -> RawIOBase | BufferedIOBase:
        return self._raw

    @property
    def closed(self) -> bool:
        if self._is_detached:
            raise ValueError("raw stream has been detached")
        return self._raw.closed

    def _open(self, what: str = "I/O operation on") -> None:
        if self.closed:
            raise ValueError(f"{what} closed file")

    # Writes once. Returns how much of it is written.
    def _put(self, data: bytes) -> int:
        raw = self._raw
        count = raw.write(data) if isinstance(raw, RawIOBase) else raw.write(data)
        if count is None:
            RefuseLater(False, "writing to a file that takes nothing yet is not supported yet")
            return 0
        if not 0 <= count <= len(data):
            raise OSError(f"raw write() returned invalid length {count} (should have been between 0 and {len(data)})")
        return count

    def _send(self) -> None:
        while self._data:
            count = self._put(bytes(self._data))
            del self._data[:count]

    def write(self, buffer: bytes | bytearray) -> int:
        self._open("write to")
        data = bytes(buffer)
        at = 0
        if len(data) > self._size - len(self._data):
            self._send()
            while len(data) - at > self._size:
                at += self._put(data[at:])
        self._data.extend(data[at:])
        return len(data)

    def writable(self) -> bool:
        return self._raw.writable()

    def seekable(self) -> bool:
        return self._raw.seekable()

    def seek(self, target: int, whence: int = 0) -> int:
        self._open("seek of")
        if whence not in (0, 1, 2):
            raise ValueError(f"whence value {whence} unsupported")
        if not self._raw.seekable():
            raise UnsupportedOperation("File or stream is not seekable.")
        self._send()
        return self._raw.seek(target, whence)

    def tell(self) -> int:
        self._open()
        return self._raw.tell() + len(self._data)

    def truncate(self, pos: int | None = None, /) -> int:
        self._open("truncate of")
        self._send()
        return self._raw.truncate(self._raw.tell() if pos is None else pos)

    def flush(self) -> None:
        self._open("flush of")
        self._send()

    def fileno(self) -> int:
        return self._raw.fileno()

    def isatty(self) -> bool:
        return self._raw.isatty()

    def close(self) -> None:
        if not self.closed:
            try:
                self._send()
            finally:
                self._raw.close()

    def detach(self) -> RawIOBase | BufferedIOBase:
        self.flush()
        self._is_detached = True
        return self._raw

# Two files that are used as one, such as those of a connection.
class BufferedRWPair(BufferedIOBase):
    __module__ = "_io"

    def __init__(
        self, reader: RawIOBase | BufferedIOBase, writer: RawIOBase | BufferedIOBase,
        buffer_size: int = DEFAULT_BUFFER_SIZE, /
    ) -> None:
        self._reader = _buffered_reader(reader, buffer_size)
        self._writer = _buffered_writer(writer, buffer_size)

    @property
    def closed(self) -> bool:
        return self._writer.closed

    def read(self, size: int | None = -1) -> bytes:
        return self._reader.read(size)

    def readline(self, size: int | None = -1) -> bytes:
        return self._reader.readline(size)

    def peek(self, size: int = 0, /) -> bytes:
        return self._reader.peek(size)

    def read1(self, size: int = -1, /) -> bytes:
        return self._reader.read1(size)

    def write(self, buffer: bytes | bytearray) -> int:
        return self._writer.write(buffer)

    def flush(self) -> None:
        self._writer.flush()

    def readable(self) -> bool:
        return self._reader.readable()

    def writable(self) -> bool:
        return self._writer.writable()

    def isatty(self) -> bool:
        return self._writer.isatty() or self._reader.isatty()

    def close(self) -> None:
        try:
            self._writer.close()
        finally:
            self._reader.close()
