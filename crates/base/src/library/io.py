# Later: BufferedReader.raw BufferedWriter.raw BufferedRandom.raw TextIOWrapper.newlines StringIO.newlines StringIO.line_buffering TextIOBase.newlines TextIOBase.encoding TextIOBase.errors StringIO.encoding StringIO.errors TextIOWrapper.__init_subclass__ BufferedReader.__init_subclass__ BufferedWriter.__init_subclass__ BufferedRandom.__init_subclass__
# Files, and texts that can stand in for one. A function without code is one of the runtime.
from typing import Callable, Iterable, Literal, Protocol, Self, StrPath
from builtins import BlockingIOError
def FileOpen[F: (TextIOWrapper, _BufferedFile)](owner: F, path: str, mode: str) -> int: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def BytesViews(data: bytearray, change: int) -> int: ...
def FileOpenWith(owner: TextIOWrapper, path: str, mode: str, buffering: int, encoding: str | None, errors: str | None, newline: str | None) -> int: ...
def FileRead(file: TextIOWrapper, size: int) -> str: ...
def FileLine(file: TextIOWrapper, size: int) -> str: ...
def FileWrite(file: TextIOWrapper, text: str) -> None: ...
def FileLends[F: (TextIOWrapper, _BufferedFile)](file: F) -> None: ...
def FileChange(file: TextIOWrapper, encoding: str | None, errors: str | None, newline: str | None, by_line: int) -> None: ...
def FileFlush[F: (TextIOWrapper, _BufferedFile)](file: F) -> None: ...
def FileClose[F: (TextIOWrapper, _BufferedFile)](file: F) -> None: ...
def FileSeek[F: (TextIOWrapper, _BufferedFile)](file: F, offset: int, whence: int) -> int: ...
def FileTell[F: (TextIOWrapper, _BufferedFile)](file: F) -> int: ...
def FileCut[F: (TextIOWrapper, _BufferedFile)](file: F, size: int) -> int: ...
def FileNumber[F: (TextIOWrapper, _BufferedFile)](file: F) -> int: ...
def FileIsTerminal[F: (TextIOWrapper, _BufferedFile)](file: F) -> bool: ...
def FileAsBytes(file: _BufferedFile) -> None: ...
def FileReadBytes(file: _BufferedFile, size: int) -> bytes: ...
def FileLineBytes(file: _BufferedFile, size: int) -> bytes: ...
def FilePeek(file: _BufferedFile) -> bytes: ...
def FileWriteBytes[B: (bytes, bytearray)](file: _BufferedFile, data: B) -> None: ...
def SysPlatform() -> str: ...

SEEK_SET = 0
SEEK_CUR = 1
SEEK_END = 2
DEFAULT_BUFFER_SIZE = 131072
# What ends a line of a text in a file, unless somebody says something else.
_LINE_END = "\r\n" if SysPlatform() == "win32" else "\n"

class UnsupportedOperation(OSError, ValueError): pass

def text_encoding(encoding: str | None, stacklevel: int = 2, /) -> str:
    return "utf-8" if encoding is None else encoding

class Reader[T](Protocol):
    def read(self, size: int = ..., /) -> T: ...

class Writer[T](Protocol):
    def write(self, data: T, /) -> int: ...

class IOBase:
    # The place of a file among those of the runtime, which looks for it here, or -1 for a closed
    # one. All others only have a number that none of those has.
    _number: int = 1099511627776

    @property
    def closed(self) -> bool:
        return self._number < 0

    def _check(self) -> None:
        if self.closed:
            raise ValueError("I/O operation on closed file.")

    def __enter__(self) -> Self:
        self._check()
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    def seek(self, offset: int, whence: int = 0, /) -> int:
        raise UnsupportedOperation("seek")

    def tell(self) -> int:
        return self.seek(0, 1)

    def truncate(self, size: int | None = None, /) -> int:
        raise UnsupportedOperation("truncate")

    def flush(self) -> None:
        self._check()

    def close(self) -> None:
        if not self.closed:
            try:
                self.flush()
            finally:
                self._number = -1

    def fileno(self) -> int:
        raise UnsupportedOperation("fileno")

    def isatty(self) -> bool:
        self._check()
        return False

    def readable(self) -> bool:
        return False

    def writable(self) -> bool:
        return False

    def seekable(self) -> bool:
        return False

class TextIOBase(IOBase):
    def __iter__(self) -> "TextIOBase":
        return self

    def __next__(self) -> str:
        line = self.readline()
        if not line:
            raise StopIteration
        return line

    def detach(self) -> IOBase:
        raise UnsupportedOperation("detach")

    def read(self, size: int = -1) -> str:
        raise UnsupportedOperation("read")

    def readline(self, size: int = -1) -> str:
        raise UnsupportedOperation("readline")

    def readlines(self, hint: int = -1) -> list[str]:
        lines: list[str] = []
        size = 0
        line = self.readline()
        while line:
            lines.append(line)
            size += len(line)
            if 0 < hint <= size:
                break
            line = self.readline()
        return lines

    def write(self, text: str) -> int:
        raise UnsupportedOperation("write")

    def writelines(self, lines: Iterable[str]) -> None:
        for line in lines:
            self.write(line)

class TextIOWrapper(TextIOBase):
    __module__ = "_io"
    # Whether each line is written right away, if somebody has said so.
    _by_line: int = -1

    def __init__(self, number: int, name: str, mode: str) -> None:
        self._number = number
        self._path = name
        self._mode = mode
        self.encoding = "utf-8"
        self.errors = "strict"

    def __repr__(self) -> str:
        return f"<_io.TextIOWrapper name={_shown(self._path)} mode={self._mode!r} encoding={self.encoding!r}>"

    # Only `open` gives a file one. A wrapper that a program makes has none.
    @property
    def mode(self) -> str:
        if not self._mode:
            raise AttributeError("'_io.TextIOWrapper' object has no attribute 'mode'")
        return self._mode

    @property
    def name(self) -> str:
        return _name_of(self._path)

    def __enter__(self) -> "TextIOWrapper":
        # It only has to be open.
        FileFlush(self)
        return self

    @property
    def line_buffering(self) -> bool:
        if self._by_line >= 0:
            return self._by_line > 0
        return self._number == 2 or self._number >= 0 and FileIsTerminal(self)

    @property
    def write_through(self) -> bool:
        return False

    def reconfigure(
        self, *, encoding: str | None = None, errors: str | None = None, newline: str | None = "?",
        line_buffering: bool | None = None, write_through: bool | None = None
    ) -> None:
        RefuseLater(not write_through, "`write_through` is not supported yet")
        by_line = -1 if line_buffering is None else int(line_buffering)
        FileChange(self, encoding, errors, newline, by_line)
        if by_line >= 0:
            self._by_line = by_line
        if encoding is not None:
            self.encoding = encoding
            self.errors = "strict"
        if errors is not None:
            self.errors = errors

    def detach(self) -> BufferedIOBase:
        RefuseLater(self._number < 0, "`detach` of a file from `open` or `sys` is not supported yet")
        raise ValueError("I/O operation on closed file.")

    @property
    def buffer(self) -> BufferedIOBase:
        RefuseLater(0 <= self._number <= 2, "the `buffer` of a file that a program has opened is not supported yet")
        if self._number > 0:
            return BufferedWriter(self._number, self._path, "wb")
        buffer = BufferedReader(0, self._path, "rb")
        FileAsBytes(buffer)
        return buffer

    def __next__(self) -> str:
        line = FileLine(self, -2)
        if not line:
            raise StopIteration
        return line

    def read(self, size: int = -1) -> str:
        return FileRead(self, size)

    def readline(self, size: int = -1) -> str:
        return FileLine(self, size)

    def write(self, text: str) -> int:
        FileWrite(self, text)
        return len(text)

    def seek(self, offset: int, whence: int = 0) -> int:
        return FileSeek(self, offset, whence)

    def tell(self) -> int:
        return FileTell(self)

    def truncate(self, pos: int | None = None, /) -> int:
        return _cut(self, pos)

    def flush(self) -> None:
        FileFlush(self)

    def close(self) -> None:
        FileClose(self)
        self._number = -1

    def fileno(self) -> int:
        return FileNumber(self)

    def isatty(self) -> bool:
        return FileIsTerminal(self)

    def readable(self) -> bool:
        FileNumber(self)
        return self._mode.startswith("r") or "+" in self._mode

    def writable(self) -> bool:
        FileNumber(self)
        return self._mode[0] in "wax" or "+" in self._mode

    def seekable(self) -> bool:
        return self._number > 2

# A file that was opened by its number has that after a zero byte instead of a path.
def _shown(path: str) -> str:
    return path[1:] if path.startswith("\0") else repr(path)

def _name_of(path: str) -> str:
    RefuseLater(not path.startswith("\0"), "the `name` of a file that was opened by its number is not supported yet")
    return path

def _cut[F: (TextIOWrapper, _BufferedFile)](file: F, size: int | None) -> int:
    # The system refuses -2, as it does all sizes below zero.
    found = FileCut(file, -1 if size is None else max(size, -2) if size != -1 else -2)
    if found < 0:
        raise UnsupportedOperation("truncate")
    return found

def open(file: StrPath, mode: Literal["rb", "br"], buffering: int = -1) -> BufferedReader:
    return _with_bytes(BufferedReader(-1, file, "rb"), "r", buffering)

def open(file: StrPath, mode: Literal["wb", "bw", "ab", "ba", "xb", "bx"], buffering: int = -1) -> BufferedWriter:
    kind = mode.replace("b", "")
    return _with_bytes(BufferedWriter(-1, file, kind + "b"), kind, buffering)

def open(file: StrPath, mode: Literal[
    "rb+", "r+b", "br+", "b+r", "+rb", "+br", "wb+", "w+b", "bw+", "b+w", "+wb", "+bw",
    "ab+", "a+b", "ba+", "b+a", "+ab", "+ba", "xb+", "x+b", "bx+", "b+x", "+xb", "+bx"
], buffering: int = -1) -> BufferedRandom:
    kind = mode.replace("b", "").replace("+", "")
    return _with_bytes(BufferedRandom(-1, file, kind + "b+"), kind + "+", buffering)

def open(
    file: StrPath,
    mode: str = "r",
    buffering: int = -1,
    encoding: str | None = None,
    errors: str | None = None,
    newline: str | None = None,
) -> TextIOWrapper:
    opened = TextIOWrapper(-1, file, mode)
    if encoding is None and errors is None and newline is None and buffering < 0:
        opened._number = FileOpen(opened, file, mode)
    else:
        opened._number = FileOpenWith(opened, file, mode, buffering, encoding, errors, newline)
        if encoding is not None:
            opened.encoding = encoding
        if errors is not None:
            opened.errors = errors
    if buffering == 1:
        opened._by_line = 1
    return opened

def open(
    file: StrPath, mode: str = "r", buffering: int = -1, encoding: str | None = None, errors: str | None = None,
    newline: str | None = None, closefd: bool = True
) -> TextIOWrapper:
    if not closefd:
        raise ValueError("Cannot use closefd=False with file name")
    return open(file, mode, buffering, encoding, errors, newline)

def open(
    file: StrPath, mode: str = "r", buffering: int = -1, encoding: str | None = None, errors: str | None = None,
    newline: str | None = None, closefd: bool = True, *, opener: Callable[[str, int], int]
) -> TextIOWrapper:
    RefuseLater(False, "`opener` is not supported yet; `os.open` returns a number that `open` takes")
    return open(file, mode)

def open(file: int, mode: Literal["rb", "br"], buffering: int = -1, *, closefd: bool = True) -> BufferedReader:
    return _lent(open(f"\0{file}", mode, buffering), closefd)

def open(
    file: int, mode: Literal["wb", "bw", "ab", "ba", "xb", "bx"], buffering: int = -1, *, closefd: bool = True
) -> BufferedWriter:
    return _lent(open(f"\0{file}", mode, buffering), closefd)

def open(file: int, mode: Literal[
    "rb+", "r+b", "br+", "b+r", "+rb", "+br", "wb+", "w+b", "bw+", "b+w", "+wb", "+bw",
    "ab+", "a+b", "ba+", "b+a", "+ab", "+ba", "xb+", "x+b", "bx+", "b+x", "+xb", "+bx"
], buffering: int = -1, *, closefd: bool = True) -> BufferedRandom:
    return _lent(open(f"\0{file}", mode, buffering), closefd)

def open(
    file: int, mode: str = "r", buffering: int = -1, encoding: str | None = None, errors: str | None = None,
    newline: str | None = None, closefd: bool = True
) -> TextIOWrapper:
    return _lent(open(f"\0{file}", mode, buffering, encoding, errors, newline), closefd)

# Without `closefd`, somebody else closes the file of the system.
def _lent[F: (TextIOWrapper, BufferedReader, BufferedWriter, BufferedRandom)](file: F, closefd: bool) -> F:
    if not closefd:
        FileLends(file)
    return file

def open_code(path: str) -> BufferedReader:
    return open(path, "rb")

def _with_bytes[F: (BufferedReader, BufferedWriter, BufferedRandom)](opened: F, mode: str, buffering: int) -> F:
    RefuseLater(buffering != 0, "a file without a buffer is only supported with `buffering=0` in the call")
    opened._number = FileOpen(opened, opened._path, mode)
    FileAsBytes(opened)
    return opened

class BufferedIOBase(IOBase):
    def __iter__(self) -> "BufferedIOBase":
        self._check()
        return self

    def __next__(self) -> bytes:
        line = self.readline()
        if not line:
            raise StopIteration
        return line

    def read(self, size: int | None = -1) -> bytes:
        raise UnsupportedOperation("read")

    def readline(self, size: int | None = -1) -> bytes:
        raise UnsupportedOperation("read")

    def readlines(self, hint: int | None = -1) -> list[bytes]:
        self._check()
        limit = -1 if hint is None else hint
        lines: list[bytes] = []
        size = 0
        line = self.readline()
        while line:
            lines.append(line)
            size += len(line)
            if 0 < limit <= size:
                break
            line = self.readline()
        return lines

    def read1(self, size: int = -1, /) -> bytes:
        raise UnsupportedOperation("read1")

    def readinto(self, buffer: bytearray, /) -> int:
        return _put(self.read(len(buffer)), buffer)

    def readinto(self, buffer: memoryview, /) -> int:
        return _put_in_view(self.read(len(buffer)), buffer)

    def readinto1(self, buffer: bytearray, /) -> int:
        return _put(self.read1(len(buffer)), buffer)

    def readinto1(self, buffer: memoryview, /) -> int:
        return _put_in_view(self.read1(len(buffer)), buffer)

    def detach(self) -> IOBase:
        raise UnsupportedOperation("detach")

    def write(self, buffer: bytes | bytearray) -> int:
        raise UnsupportedOperation("write")

    def writelines(self, lines: Iterable[bytes]) -> None:
        self._check()
        for line in lines:
            self.write(line)

# Puts what was read where the program wants it.
def _put(data: bytes, buffer: bytearray) -> int:
    buffer[:len(data)] = data
    return len(data)

def _put_in_view(data: bytes, buffer: memoryview) -> int:
    buffer[:len(data)] = data
    return len(data)

class _BufferedFile(BufferedIOBase):

    def __init__(self, number: int, name: str, mode: str) -> None:
        self._number = number
        self._path = name
        self.mode = mode

    def __repr__(self) -> str:
        return f"<_io.{type(self).__name__} name={_shown(self._path)}>"

    @property
    def name(self) -> str:
        return _name_of(self._path)

    def _open(self, what: str = "I/O operation on") -> None:
        if self._number < 0:
            raise ValueError(f"{what} closed file")

    def _read(self, size: int | None) -> bytes:
        self._open("read of")
        if size is not None and size < -1:
            raise ValueError("read length must be non-negative or -1")
        return FileReadBytes(self, -1 if size is None else size)

    def _readline(self, size: int | None) -> bytes:
        self._open("readline of")
        return FileLineBytes(self, -1 if size is None else size)

    def _write(self, data: bytes | bytearray) -> int:
        self._open("write to")
        if isinstance(data, bytes):
            FileWriteBytes(self, data)
        else:
            FileWriteBytes(self, data)
        return len(data)

    def seek(self, target: int, whence: int = 0) -> int:
        self._open("seek of")
        return FileSeek(self, target, whence)

    def tell(self) -> int:
        self._open()
        return FileTell(self)

    def truncate(self, pos: int | None = None, /) -> int:
        self._open("truncate of")
        return _cut(self, pos)

    def flush(self) -> None:
        self._open("flush of")
        FileFlush(self)

    def close(self) -> None:
        FileClose(self)
        self._number = -1

    def fileno(self) -> int:
        self._open()
        return FileNumber(self)

    def isatty(self) -> bool:
        self._open()
        return FileIsTerminal(self)

    def seekable(self) -> bool:
        self._open()
        return self._number > 2

class _ReadingFile(_BufferedFile):
    def read(self, size: int | None = -1) -> bytes:
        return self._read(size)

    def readline(self, size: int | None = -1) -> bytes:
        return self._readline(size)

    def peek(self, size: int = 0, /) -> bytes:
        self._open("peek of")
        return FilePeek(self)

    def read1(self, size: int = -1, /) -> bytes:
        self._open("read of")
        ready = len(FilePeek(self))
        return FileReadBytes(self, ready if size < 0 else min(size, ready))

    def readable(self) -> bool:
        self._open()
        return True

class BufferedReader(_ReadingFile):
    __module__ = "_io"

    def __enter__(self) -> "BufferedReader":
        self._check()
        return self

    def flush(self) -> None:
        self._check()

class BufferedWriter(_BufferedFile):
    __module__ = "_io"

    def __enter__(self) -> "BufferedWriter":
        self._check()
        return self

    def write(self, buffer: bytes | bytearray) -> int:
        return self._write(buffer)

    def writable(self) -> bool:
        self._open()
        return True

class BufferedRandom(_ReadingFile):
    __module__ = "_io"

    def __enter__(self) -> "BufferedRandom":
        self._check()
        return self

    def write(self, buffer: bytes | bytearray) -> int:
        return self._write(buffer)

    def readable(self) -> bool:
        self._open()
        return True

    def writable(self) -> bool:
        self._open()
        return True

class BytesIO(BufferedIOBase):
    __module__ = "_io"

    def __init__(self, initial_bytes: bytes = b"") -> None:
        self._data = bytearray(initial_bytes)
        self._at = 0
        # Whether there ever was a view of the bytes, and nothing may change their number.
        self._is_viewed = False

    def __enter__(self) -> "BytesIO":
        self._check()
        return self

    def getvalue(self) -> bytes:
        self._check()
        return bytes(self._data)

    def getbuffer(self) -> memoryview:
        self._check()
        self._is_viewed = True
        return memoryview(self._data)

    # Python has an error for this. Only what ends a view for sure can say when there is none left.
    def _check_views(self) -> None:
        RefuseLater(BytesViews(self._data, 0) == 0, "changing a `BytesIO` while a view of `getbuffer()` can still be "
            "there, which `with` or `.release()` ends, is not supported yet")

    def read1(self, size: int = -1, /) -> bytes:
        return self.read(size)

    def _take(self, end: int) -> bytes:
        start = self._at
        if end <= start:
            return b""
        self._at = end
        return bytes(self._data[start:end])

    def read(self, size: int | None = -1) -> bytes:
        self._check()
        end = len(self._data)
        if size is not None and 0 <= size < end - self._at:
            end = self._at + size
        return self._take(end)

    def readline(self, size: int | None = -1) -> bytes:
        self._check()
        end = self._at
        last = len(self._data)
        if size is not None and 0 <= size < last - end:
            last = end + size
        while end < last:
            end += 1
            if self._data[end - 1] == 10:
                break
        return self._take(end)

    def write(self, buffer: bytes | bytearray) -> int:
        self._check()
        if self._is_viewed:
            self._check_views()
        count = len(buffer)
        if count == 0:
            return 0
        gap = self._at - len(self._data)
        if gap > 0:
            self._data.extend(b"\0" * gap)
        end = self._at + count
        if gap >= 0:
            self._data.extend(buffer)
        elif isinstance(buffer, bytes):
            self._data[self._at : end] = buffer
        else:
            self._data[self._at : end] = buffer
        self._at = end
        return count

    def seek(self, target: int, whence: int = 0) -> int:
        self._check()
        if whence == 0:
            if target < 0:
                raise ValueError(f"negative seek value {target}")
        elif whence == 1:
            target += self._at
        elif whence == 2:
            target += len(self._data)
        else:
            raise ValueError(f"invalid whence ({whence}, should be 0, 1 or 2)")
        self._at = max(target, 0)
        return self._at

    def truncate(self, size: int | None = None, /) -> int:
        self._check()
        if self._is_viewed:
            self._check_views()
        end = self._at if size is None else size
        if end < 0:
            raise ValueError(f"negative size value {end}")
        del self._data[end:]
        return end

    def close(self) -> None:
        if self._is_viewed:
            self._check_views()
        self._number = -1

    def readable(self) -> bool:
        self._check()
        return True

    def writable(self) -> bool:
        self._check()
        return True

    def seekable(self) -> bool:
        self._check()
        return True

class StringIO(TextIOBase):
    __module__ = "_io"

    def __init__(self, initial_value: str = "", newline: str | None = "\n") -> None:
        if newline is not None and newline not in ("", "\n", "\r", "\r\n"):
            raise ValueError(f"illegal newline value: {newline!r}")
        self._newline = newline
        self._text = initial_value
        self._at = 0
        self._text = self._translated(initial_value)

    def __enter__(self) -> "StringIO":
        return self

    def _check(self) -> None:
        if self._number < 0:
            raise ValueError("I/O operation on closed file")

    def _translated(self, text: str) -> str:
        if self._newline is None:
            return text.replace("\r\n", "\n").replace("\r", "\n")
        return text if self._newline in ("", "\n") else text.replace("\n", self._newline)

    def getvalue(self) -> str:
        self._check()
        return self._text

    def read(self, size: int = -1) -> str:
        self._check()
        start = self._at
        end = len(self._text)
        if 0 <= size < end - start:
            end = start + size
        if end <= start:
            return ""
        self._at = end
        return self._text[start:end]

    def readline(self, size: int = -1) -> str:
        self._check()
        start = self._at
        if start >= len(self._text):
            return ""
        newline = self._newline or "\n"
        end = self._text.find(newline, start) + len(newline)
        if end < start + len(newline):
            end = len(self._text)
        if self._newline == "":
            first = self._text.find("\r", start, end) + 1
            if 0 < first < end:
                end = first + 1 if self._text[first] == "\n" else first
        if 0 <= size < end - start:
            end = start + size
        self._at = end
        return self._text[start:end]

    def write(self, text: str) -> int:
        self._check()
        size, count = len(self._text), len(text)
        text = self._translated(text)
        if not text:
            return 0
        if self._at > size:
            self._text += "\0" * (self._at - size)
        end = self._at + len(text)
        if self._at >= size:
            self._text += text
        else:
            self._text = self._text[: self._at] + text + self._text[end:]
        self._at = end
        return count

    def seek(self, offset: int, whence: int = 0) -> int:
        self._check()
        if whence == 0:
            if offset < 0:
                raise ValueError(f"Negative seek position {offset}")
            self._at = offset
        elif offset != 0:
            raise OSError("Can't do nonzero cur-relative seeks")
        elif whence == 2:
            self._at = len(self._text)
        return self._at

    def truncate(self, size: int | None = None, /) -> int:
        self._check()
        end = self._at if size is None else size
        if end < 0:
            raise ValueError(f"negative pos value {end}")
        self._text = self._text[:end]
        return end

    def close(self) -> None:
        self._number = -1

    def readable(self) -> bool:
        self._check()
        return True

    def writable(self) -> bool:
        self._check()
        return True

    def seekable(self) -> bool:
        self._check()
        return True

def _error(number: int, text: str) -> OSError:
    error = OSError(f"[Errno {number}] {text}")
    error._args = f"{number}, {text!r}"
    return error

# Opens the file around another one, for reading or writing bytes.
def _opened(path: StrPath | None, mode: str) -> BufferedIOBase:
    if path is None:
        raise TypeError("expected str, bytes or os.PathLike object, not NoneType")
    if mode == "r":
        return open(path, "rb")
    if mode == "w":
        return open(path, "wb")
    if mode == "a":
        return open(path, "ab")
    return open(path, "xb")

# Whoever asks for the name of a file that has none.
def _nameless(file: IOBase) -> AttributeError:
    kind = type(file).__name__
    return AttributeError(f"'{'_io.' * isinstance(file, BytesIO)}{kind}' object has no attribute 'name'")

# Text in a file of bytes that isn't one of the system.
class _TextOver(TextIOWrapper):
    __module__ = "_io"

    def __init__(
        self, buffer: BufferedIOBase, name: str | None, encoding: str | None, errors: str | None, newline: str | None
    ) -> None:
        super().__init__(1099511627776, "", "")
        self._given = name
        self._buffer = buffer
        self._is_detached = False
        self.encoding = "utf-8" if encoding is None else encoding
        self.errors = "strict" if errors is None else errors
        self._newline = newline
        # What is decoded, and how much of it somebody has read.
        self._text = ""
        self._at = 0
        # The same text with the ends that its lines have in the file, if those are others.
        self._raw = ""
        self._is_changed = False
        self._in_loop = False
        self._by_line = 0
        # What waits for the file below.
        self._waiting = bytearray()
        self._is_known = _is_known(self.encoding)

    def __repr__(self) -> str:
        name = "" if self._given is None else f" name={self._given!r}"
        return f"<_io.TextIOWrapper{name} encoding={self.encoding!r}>"

    def __enter__(self) -> "_TextOver":
        self._check()
        return self

    def __del__(self) -> None:
        if not self._is_detached:
            try:
                self.close()
            except Exception:
                pass

    def _attached(self) -> BufferedIOBase:
        if self._is_detached:
            raise ValueError("underlying buffer has been detached")
        return self._buffer

    def _check(self) -> None:
        if self._attached().closed:
            raise ValueError("I/O operation on closed file.")

    @property
    def name(self) -> str:
        if self._given is None:
            raise _nameless(self._buffer)
        return self._given

    @property
    def buffer(self) -> BufferedIOBase:
        return self._buffer

    @property
    def closed(self) -> bool:
        return self._attached().closed

    @property
    def line_buffering(self) -> bool:
        return self._by_line > 0

    def reconfigure(
        self, *, encoding: str | None = None, errors: str | None = None, newline: str | None = "?",
        line_buffering: bool | None = None, write_through: bool | None = None
    ) -> None:
        RefuseLater(not write_through, "`write_through` is not supported yet")
        self.flush()
        if encoding is not None or errors is not None or newline != "?":
            if self._text:
                raise UnsupportedOperation(
                    "It is not possible to set the encoding or newline of stream after the first read"
                )
            if newline != "?":
                self._newline = _checked_end(newline)
            if encoding is not None:
                self.encoding = encoding
                self.errors = "strict"
                self._is_known = _is_known(encoding)
            if errors is not None:
                self.errors = errors
        if line_buffering is not None:
            self._by_line = int(line_buffering)

    # Decodes the next lines. Returns whether there were any.
    def _more(self) -> bool:
        RefuseLater(self._is_known, "text in this encoding inside of another file is not supported yet")
        self._send()
        data = self._buffer.readline()
        if not data:
            return False
        if self.encoding == "utf-8-sig":
            self.encoding = "utf-8"
            data = data.removeprefix(b"\xef\xbb\xbf")
        text = data.decode(self.encoding, self.errors)
        if self._is_changed or self._newline is None and "\r" in text:
            self._raw = self._rest() + text
            text = text.replace("\r\n", "\n").replace("\r", "\n")
            self._is_changed = True
        self._text = self._text[self._at:] + text
        self._at = 0
        return True

    # What is left of the decoded text, as it is in the file.
    def _rest(self) -> str:
        if not self._is_changed or self._at == len(self._text):
            return self._text[self._at:]
        at = 0
        for _ in range(self._at):
            at += 2 if self._raw.startswith("\r\n", at) else 1
        return self._raw[at:]

    # How many bytes somebody has read so far.
    def _place(self) -> int:
        end = self._buffer.tell()
        rest = self._rest().encode(self.encoding, self.errors)
        if self._text and self._newline is None:
            # CPython can stop inside of `\r\n` there, and then its answer is a number far above all places.
            after = rest[:1] or self._buffer.read(1)
            self._buffer.seek(end)
            RefuseLater(after != b"\r", "`tell` right before a `\\r` is not supported yet")
        return end - len(rest)

    def _check_reads(self) -> None:
        self._check()
        if not self._buffer.readable():
            raise UnsupportedOperation("not readable")

    def read(self, size: int | None = -1) -> str:
        self._check_reads()
        if size is None or size < 0:
            parts = [self._text[self._at:]]
            self._text = ""
            self._at = 0
            while self._more():
                parts.append(self._text)
                self._text = ""
            return "".join(parts)
        while len(self._text) - self._at < size and self._more():
            pass
        part = self._text[self._at:self._at + size]
        self._at += len(part)
        return part

    def _line_end(self, start: int) -> int:
        text = self._text
        if self._newline is None or self._newline == "\n":
            return text.find("\n", start) + 1
        if self._newline != "":
            at = text.find(self._newline, start)
            return at + len(self._newline) if at >= 0 else 0
        for at in range(start, len(text)):
            if text[at] == "\n" or text[at] == "\r" and text[at + 1:at + 2] != "\n":
                return at + 1
        return 0

    def readline(self, size: int = -1) -> str:
        self._check_reads()
        end = self._line_end(self._at)
        while end == 0 and self._more():
            end = self._line_end(self._at)
        if end == 0:
            end = len(self._text)
        if 0 <= size < end - self._at:
            end = self._at + size
        line = self._text[self._at:end]
        self._at = end
        return line

    def __next__(self) -> str:
        self._in_loop = True
        line = self.readline()
        if not line:
            self._in_loop = False
            raise StopIteration
        return line

    # Gives what waits to the file below.
    def _send(self) -> None:
        if self._waiting:
            data = bytes(self._waiting)
            self._waiting.clear()
            self._buffer.write(data)

    def write(self, text: str) -> int:
        self._check()
        RefuseLater(self._is_known, "text in this encoding inside of another file is not supported yet")
        if not self._buffer.writable():
            raise UnsupportedOperation("not writable")
        end = _LINE_END if self._newline is None else self._newline
        shown = text.replace("\n", end) if end.startswith("\r") else text
        data = shown.encode(self.encoding, self.errors)
        if self.encoding == "utf-8-sig":
            self.encoding = "utf-8"
        self._waiting.extend(data)
        is_line = self._by_line > 0 and ("\n" in text or "\r" in text)
        # CPython also sends it in parts of this size.
        if len(self._waiting) >= 8192 or is_line:
            self._send()
        if is_line:
            self._buffer.flush()
        self._text = ""
        self._at = 0
        return len(text)

    def flush(self) -> None:
        self._check()
        self._in_loop = False
        self._send()
        self._buffer.flush()

    def close(self) -> None:
        if not self._attached().closed:
            try:
                self.flush()
            finally:
                self._buffer.close()

    def detach(self) -> BufferedIOBase:
        self._attached()
        self.flush()
        self._is_detached = True
        return self._buffer

    def fileno(self) -> int:
        self._check()
        return self._buffer.fileno()

    def isatty(self) -> bool:
        self._check()
        return self._buffer.isatty()

    def readable(self) -> bool:
        self._check()
        return self._buffer.readable()

    def writable(self) -> bool:
        self._check()
        return self._buffer.writable()

    def seekable(self) -> bool:
        self._check()
        return self._buffer.seekable()

    def truncate(self, pos: int | None = None, /) -> int:
        self.flush()
        return self._buffer.truncate(pos)

    def seek(self, offset: int, whence: int = 0) -> int:
        self._check()
        if not self._buffer.seekable():
            raise UnsupportedOperation("underlying stream is not seekable")
        if whence == 1:
            if offset != 0:
                raise UnsupportedOperation("can't do nonzero cur-relative seeks")
            offset = self.tell()
        elif whence == 2:
            if offset != 0:
                raise UnsupportedOperation("can't do nonzero end-relative seeks")
        elif whence != 0:
            raise ValueError(f"invalid whence ({whence}, should be 0, 1 or 2)")
        elif offset < 0:
            raise ValueError(f"negative seek position {offset}")
        self.flush()
        self._text = ""
        self._at = 0
        self._is_changed = False
        return self._buffer.seek(offset, 2 if whence == 2 else 0)

    def tell(self) -> int:
        self._check()
        if not self._buffer.seekable():
            raise UnsupportedOperation("underlying stream is not seekable")
        if self._in_loop:
            raise OSError("telling position disabled by next() call")
        self.flush()
        return self._place()

def _checked_end(newline: str | None) -> str | None:
    if newline is not None and newline not in ("", "\n", "\r", "\r\n"):
        raise ValueError(f"illegal newline value: {newline}")
    return newline

# The mistakes come before there is an object, which would write what is left when it goes away.
def _text_over(
    buffer: BufferedIOBase, name: str | None, encoding: str | None, errors: str | None, newline: str | None
) -> _TextOver:
    return _TextOver(buffer, name, encoding, errors, _checked_end(newline))

def _is_known(encoding: str) -> bool:
    return encoding.lower().replace("_", "-") in (
        "utf-8", "utf8", "ascii", "us-ascii", "latin-1", "latin1", "iso-8859-1", "utf-8-sig"
    )

# What `TextIOWrapper(...)` is in a program.
def _text_wrapper(
    buffer: BufferedIOBase, encoding: str | None = None, errors: str | None = None, newline: str | None = None,
    line_buffering: bool = False, write_through: bool = False
) -> TextIOWrapper:
    RefuseLater(not write_through, "`write_through` is not supported yet")
    name = buffer.name if isinstance(buffer, _BufferedFile) else None
    file = _text_over(buffer, name, encoding, errors, newline)
    file._by_line = int(line_buffering)
    return file

# What turns bytes into text, part by part.
class _Decoder(Protocol):
    def decode(self, input: bytes, final: bool = False, /) -> str: ...
    def getstate(self) -> tuple[bytes, int]: ...
    def setstate(self, state: tuple[bytes, int], /) -> None: ...
    def reset(self) -> None: ...

class IncrementalNewlineDecoder:
    __module__ = "_io"

    def __init__(self, decoder: _Decoder | None, translate: bool, errors: str = "strict") -> None:
        self._decoder = decoder
        self._translate = bool(translate)
        self._has_return = False
        self._seen = 0

    def decode(self, input: str, final: bool = False) -> str:
        if self._decoder is not None:
            raise TypeError("a bytes-like object is required, not 'str'")
        return self._translated(input, final)

    def decode(self, input: bytes, final: bool = False) -> str:
        if self._decoder is None:
            raise TypeError("decoder should return a string result, not 'bytes'")
        return self._translated(self._decoder.decode(input, final), final)

    def _translated(self, text: str, is_last: bool) -> str:
        if self._has_return and (text or is_last):
            text = "\r" + text
            self._has_return = False
        if text.endswith("\r") and not is_last:
            text = text[:-1]
            self._has_return = True
        both = text.count("\r\n")
        returns = text.count("\r") - both
        lines = text.count("\n") - both
        self._seen |= (lines > 0) + 2 * (returns > 0) + 4 * (both > 0)
        if self._translate and both + returns > 0:
            text = text.replace("\r\n", "\n").replace("\r", "\n")
        return text

    def getstate(self) -> tuple[bytes, int]:
        data, flag = (b"", 0) if self._decoder is None else self._decoder.getstate()
        return data, flag * 2 + self._has_return

    def setstate(self, state: tuple[bytes, int], /) -> None:
        self._has_return = state[1] % 2 == 1
        if self._decoder is not None:
            self._decoder.setstate((state[0], state[1] // 2))

    def reset(self) -> None:
        self._seen = 0
        self._has_return = False
        if self._decoder is not None:
            self._decoder.reset()

    @property
    def newlines(self) -> str | tuple[str, ...] | None:
        kinds = [end for bit, end in ((2, "\r"), (1, "\n"), (4, "\r\n")) if self._seen & bit]
        if not kinds:
            return None
        return kinds[0] if len(kinds) == 1 else tuple(kinds)

# A file whose content somebody has to make first. What inherits it says how.
class _MadeFile(BufferedIOBase):
    def __init__(self) -> None:
        self._data = b""
        self._at = 0
        self._place = 0
        self._is_closed = False
        self._is_reading = True

    # The next bytes, or none at the end.
    def _more(self) -> bytes:
        return b""

    # Goes back to the start.
    def _restart(self) -> None:
        raise UnsupportedOperation("seek")

    @property
    def closed(self) -> bool:
        return self._is_closed

    def _check(self) -> None:
        if self._is_closed:
            raise ValueError("I/O operation on closed file")

    def _check_reads(self, what: str) -> None:
        self._check()
        if not self._is_reading:
            raise UnsupportedOperation(what)

    def _has(self) -> bool:
        while self._at == len(self._data):
            self._data = self._more()
            self._at = 0
            if not self._data:
                return False
        return True

    def read(self, size: int | None = -1) -> bytes:
        self._check_reads("read")
        parts = bytearray()
        left = -1 if size is None else size
        while left != 0 and self._has():
            end = len(self._data) if left < 0 else min(self._at + left, len(self._data))
            parts.extend(self._data[self._at:end])
            if left > 0:
                left -= end - self._at
            self._at = end
        self._place += len(parts)
        return bytes(parts)

    def readline(self, size: int | None = -1) -> bytes:
        self._check_reads("readline")
        parts = bytearray()
        left = -1 if size is None else size
        while left != 0 and self._has():
            end = self._data.find(b"\n", self._at) + 1
            is_whole = end > 0
            if not is_whole:
                end = len(self._data)
            if 0 < left < end - self._at:
                end = self._at + left
            parts.extend(self._data[self._at:end])
            if left > 0:
                left -= end - self._at
            self._at = end
            if is_whole:
                break
        self._place += len(parts)
        return bytes(parts)

    def _skip(self, target: int) -> int:
        if target < self._place:
            self._restart()
            self._data = b""
            self._at = 0
            self._place = 0
        while self._place < target and self._has():
            step = min(target - self._place, len(self._data) - self._at)
            self._at += step
            self._place += step
        return self._place

    def seek(self, target: int, whence: int = 0) -> int:
        self._check_reads("seek")
        if whence == 1:
            target += self._place
        elif whence == 2:
            while self._has():
                self._place += len(self._data) - self._at
                self._at = len(self._data)
            target += self._place
        elif whence != 0:
            raise ValueError(f"Invalid value for whence: {whence}")
        return self._skip(max(target, 0))

    def tell(self) -> int:
        self._check()
        return self._place

    def readable(self) -> bool:
        self._check()
        return self._is_reading

    def writable(self) -> bool:
        self._check()
        return not self._is_reading

    def seekable(self) -> bool:
        self._check()
        return self._is_reading

    def read1(self, size: int = -1, /) -> bytes:
        self._check_reads("read1")
        if size == 0 or not self._has():
            return b""
        start = self._at
        self._at = len(self._data) if size < 0 else min(start + size, len(self._data))
        self._place += self._at - start
        return self._data[start:self._at]

    # What is there already, or the next part of it.
    def peek(self, size: int = 0, /) -> bytes:
        self._check_reads("peek")
        return self._data[self._at:] if self._has() else b""
