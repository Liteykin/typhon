# Later: _TemporaryFileWrapper.file _TemporaryFileWrapper.delete SpooledTemporaryFile.name SpooledTemporaryFile.detach
# Files and folders for a while, with names that nobody can guess.
import os
from io import BufferedIOBase, BufferedRandom, BufferedWriter, BytesIO, TextIOWrapper, FileOpenWith, UnsupportedOperation
from io import _TextOver, _with_bytes, open
from os import _DELETED, _FOR_BYTES, _OWN
from shutil import rmtree
from typing import Iterable, Literal, StrPath
def FileDelete[F: (_TemporaryFileWrapper, _TemporaryBytes, _TemporaryWriter)](file: F, path: str, with_close: int) -> None: ...
def FileEnd[F: (_TemporaryFileWrapper, _TemporaryBytes, _TemporaryWriter)](owner: F) -> None: ...
def OsRandom() -> int: ...

template = "tmp"

# How often a name can be taken already.
TMP_MAX = 20

_IS_WINDOWS = os.name == "nt"

# The folder, once somebody asked for it.
tempdir: str | None = None

def gettempprefix() -> str:
    return template

def gettempprefixb() -> bytes:
    return template.encode()

def gettempdir() -> str:
    global tempdir
    if tempdir is None:
        tempdir = _usable_folder()
    return tempdir

def gettempdirb() -> bytes:
    return gettempdir().encode()

def _usable_folder() -> str:
    named = [os.environ.get(name, "") for name in ("TMPDIR", "TEMP", "TMP")]
    usual = ["/tmp", "/var/tmp", "/usr/tmp"]
    if _IS_WINDOWS:
        usual = [os.path.expanduser("~\\AppData\\Local\\Temp"), os.path.expandvars("%SYSTEMROOT%\\Temp"),
                 "c:\\temp", "c:\\tmp", "\\temp", "\\tmp"]
    folders = [os.path.abspath(name) for name in [*named, *usual, "."] if name]
    for folder in folders:
        if _is_usable(folder):
            return folder
    raise FileNotFoundError(f"[Errno 2] No usable temporary directory found in {folders}")

# Whether files can be made in a folder. Not every system knows that without trying it.
def _is_usable(folder: str) -> bool:
    try:
        file, path = mkstemp(dir=folder)
    except OSError:
        return False
    os.close(file)
    os.unlink(path)
    return True

def _name_for(suffix: str | None, prefix: str | None, dir: StrPath | None) -> str:
    number = OsRandom()
    name = "".join(["abcdefghijklmnopqrstuvwxyz012345"[number >> 5 * place & 31] for place in range(8)])
    whole = (template if prefix is None else prefix) + name + (suffix or "")
    return os.path.abspath(os.path.join(gettempdir() if dir is None else dir, whole))

def mkdtemp(suffix: str | None = None, prefix: str | None = None, dir: StrPath | None = None) -> str:
    for _ in range(TMP_MAX):
        path = _name_for(suffix, prefix, dir)
        try:
            os.mkdir(path, 0o700)
        except FileExistsError:
            continue
        return path
    raise FileExistsError("[Errno 17] No usable temporary directory name found")

def mktemp(suffix: str = "", prefix: str = "tmp", dir: StrPath | None = None) -> str:
    for _ in range(TMP_MAX):
        path = _name_for(suffix, prefix, dir)
        if not os.path.lexists(path):
            return path
    raise FileExistsError("[Errno 17] No usable temporary filename found")

def mkstemp(suffix: str | None = None, prefix: str | None = None, dir: StrPath | None = None, text: bool = False) -> tuple[int, str]:
    return _made(suffix, prefix, dir, 0 if text else _FOR_BYTES)

def _made(suffix: str | None, prefix: str | None, dir: StrPath | None, flags: int) -> tuple[int, str]:
    flags |= os.O_RDWR | os.O_CREAT | os.O_EXCL | _OWN
    for _ in range(TMP_MAX):
        path = _name_for(suffix, prefix, dir)
        try:
            return os.open(path, flags, 0o600), path
        except FileExistsError:
            continue
    raise FileExistsError("[Errno 17] No usable temporary file name found")

class TemporaryDirectory:
    def __init__(self, suffix: str | None = None, prefix: str | None = None, dir: StrPath | None = None,
                 ignore_cleanup_errors: bool = False, *, delete: bool = True) -> None:
        self.name = mkdtemp(suffix, prefix, dir)
        self._ignores_errors = ignore_cleanup_errors
        self._deletes = delete

    def __repr__(self) -> str:
        return f"<TemporaryDirectory {self.name!r}>"

    def __enter__(self) -> str:
        return self.name

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        if self._deletes:
            self.cleanup()

    def cleanup(self) -> None:
        if os.path.exists(self.name):
            rmtree(self.name, self._ignores_errors)

    # This runs when nobody needs the folder any more.
    def _give_up(self) -> None:
        if self._deletes:
            self.cleanup()

class _TemporaryFileWrapper(TextIOWrapper):
    # `stays` says that the file is only deleted with this object.
    def __init__(self, handle: int, mode: str, path: str, stays: bool) -> None:
        super().__init__(-1, f"\0{handle}", mode)
        self._place = path
        self._stays = stays

    def __repr__(self) -> str:
        return f"<_TemporaryFileWrapper file=<_io.TextIOWrapper name={self._place!r} mode={self.mode!r} encoding={self.encoding!r}>>"

    @property
    def name(self) -> str:
        return self._place

    def __enter__(self) -> "_TemporaryFileWrapper":
        super().__enter__()
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()
        if self._stays:
            FileEnd(self)

class _TemporaryBytes(BufferedRandom):
    # `stays` says that the file is only deleted with this object.
    def __init__(self, handle: int, mode: str, path: str, stays: bool) -> None:
        super().__init__(-1, f"\0{handle}", mode)
        self._place = path
        self._stays = stays

    def __repr__(self) -> str:
        return f"<_TemporaryFileWrapper file=<_io.BufferedRandom name={self._place!r}>>"

    @property
    def name(self) -> str:
        return self._place

    def __enter__(self) -> "_TemporaryBytes":
        super().__enter__()
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()
        if self._stays:
            FileEnd(self)

class _TemporaryWriter(BufferedWriter):
    # `stays` says that the file is only deleted with this object.
    def __init__(self, handle: int, mode: str, path: str, stays: bool) -> None:
        super().__init__(-1, f"\0{handle}", mode)
        self._place = path
        self._stays = stays

    def __repr__(self) -> str:
        return f"<_TemporaryFileWrapper file=<_io.BufferedWriter name={self._place!r}>>"

    @property
    def name(self) -> str:
        return self._place

    def __enter__(self) -> "_TemporaryWriter":
        super().__enter__()
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()
        if self._stays:
            FileEnd(self)

def _kept[F: (_TemporaryFileWrapper, _TemporaryBytes, _TemporaryWriter)](file: F, delete: bool) -> F:
    if delete:
        FileDelete(file, file._place, 0 if file._stays else 1)
    return file

def _kind(mode: str) -> str:
    return mode.replace("b", "").replace("+", "")

def _only_bytes(encoding: str | None, errors: str | None, newline: str | None) -> None:
    given = "an encoding" if encoding is not None else "an errors" if errors is not None else "a newline"
    if encoding is not None or errors is not None or newline is not None:
        raise ValueError(f"binary mode doesn't take {given} argument")

# Windows itself can delete a file as soon as nobody has it open.
def _named(suffix: str | None, prefix: str | None, dir: StrPath | None, is_short: bool) -> tuple[int, str]:
    return _made(suffix, prefix, dir, _FOR_BYTES | (_DELETED if is_short else 0))

def NamedTemporaryFile(
    mode: Literal["wb", "bw", "ab", "ba", "xb", "bx"],
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    delete: bool = True,
    *,
    errors: str | None = None,
    delete_on_close: bool = True,
) -> _TemporaryWriter:
    _only_bytes(encoding, errors, newline)
    handle, path = _named(suffix, prefix, dir, delete and delete_on_close)
    file = _TemporaryWriter(handle, _kind(mode) + "b", path, delete and not delete_on_close)
    _with_bytes(file, mode.replace("b", ""), buffering)
    return _kept(file, delete)

def NamedTemporaryFile(
    mode: Literal[
    "rb+", "r+b", "br+", "b+r", "+rb", "+br", "wb+", "w+b", "bw+", "b+w", "+wb", "+bw",
    "ab+", "a+b", "ba+", "b+a", "+ab", "+ba", "xb+", "x+b", "bx+", "b+x", "+xb", "+bx"
] = "w+b",
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    delete: bool = True,
    *,
    errors: str | None = None,
    delete_on_close: bool = True,
) -> _TemporaryBytes:
    _only_bytes(encoding, errors, newline)
    handle, path = _named(suffix, prefix, dir, delete and delete_on_close)
    file = _TemporaryBytes(handle, _kind(mode) + "b+", path, delete and not delete_on_close)
    _with_bytes(file, mode.replace("b", ""), buffering)
    return _kept(file, delete)

def NamedTemporaryFile(
    mode: str,
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    delete: bool = True,
    *,
    errors: str | None = None,
    delete_on_close: bool = True,
) -> _TemporaryFileWrapper:
    handle, path = _named(suffix, prefix, dir, delete and delete_on_close)
    file = _TemporaryFileWrapper(handle, mode, path, delete and not delete_on_close)
    try:
        file._number = FileOpenWith(file, f"\0{handle}", mode, buffering, encoding, errors, newline)
    except BaseException:
        os.unlink(path)
        raise
    if encoding is not None:
        file.encoding = encoding
    if errors is not None:
        file.errors = errors
    return _kept(file, delete)

# Only Windows needs a name for every file.
def _nameless(suffix: str | None, prefix: str | None, dir: StrPath | None) -> int:
    handle, path = mkstemp(suffix, prefix, dir)
    os.unlink(path)
    return handle

def TemporaryFile(
    mode: Literal["wb", "bw", "ab", "ba", "xb", "bx"],
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    *,
    errors: str | None = None,
) -> BufferedWriter:
    if _IS_WINDOWS:
        return NamedTemporaryFile(mode, buffering, encoding, newline, suffix, prefix, dir, errors=errors)
    _only_bytes(encoding, errors, newline)
    return open(_nameless(suffix, prefix, dir), mode, buffering)

def TemporaryFile(
    mode: Literal[
    "rb+", "r+b", "br+", "b+r", "+rb", "+br", "wb+", "w+b", "bw+", "b+w", "+wb", "+bw",
    "ab+", "a+b", "ba+", "b+a", "+ab", "+ba", "xb+", "x+b", "bx+", "b+x", "+xb", "+bx"
] = "w+b",
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    *,
    errors: str | None = None,
) -> BufferedRandom:
    if _IS_WINDOWS:
        return NamedTemporaryFile(mode, buffering, encoding, newline, suffix, prefix, dir, errors=errors)
    _only_bytes(encoding, errors, newline)
    return open(_nameless(suffix, prefix, dir), mode, buffering)

def TemporaryFile(
    mode: str,
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    *,
    errors: str | None = None,
) -> TextIOWrapper:
    if _IS_WINDOWS:
        return NamedTemporaryFile(mode, buffering, encoding, newline, suffix, prefix, dir, errors=errors)
    return open(_nameless(suffix, prefix, dir), mode, buffering, encoding, errors, newline)

# How many bytes CPython decodes at a time.
_CHUNK = 8192

class _SpooledText(_TextOver):
    def __init__(self, file: SpooledTemporaryFile, encoding: str | None, errors: str | None, newline: str | None) -> None:
        super().__init__(file, "", encoding, errors, newline)
        self._mode = file._mode
        self._spooled = file
        # Where the reading began, unless something was written since then.
        self._start = -1

    def __enter__(self) -> "_SpooledText":
        if self.closed:
            raise ValueError("Cannot enter context with closed file")
        return self

    def _more(self) -> bool:
        if self._start < 0:
            self._start = self._spooled.tell()
        return super()._more()

    def rollover(self) -> None:
        self._spooled.rollover()

    def tell(self) -> int:
        self._check()
        return self._place()

    def seek(self, offset: int, whence: int = 0) -> int:
        self._check()
        if whence == 1:
            if offset != 0:
                raise UnsupportedOperation("can't do nonzero cur-relative seeks")
            offset = self._place()
        elif whence == 2:
            if offset != 0:
                raise UnsupportedOperation("can't do nonzero end-relative seeks")
            offset = self._spooled.seek(0, 2)
        elif whence != 0:
            raise ValueError(f"invalid whence ({whence}, should be 0, 1 or 2)")
        elif offset < 0:
            raise ValueError(f"negative seek position {offset}")
        self._forget()
        return self._spooled.seek(offset)

    def _forget(self) -> None:
        self._text = ""
        self._at = 0
        self._is_changed = False
        self._start = -1

    def write(self, text: str) -> int:
        self._check()
        if self._start >= 0:
            # CPython goes on after the last chunk that it has decoded.
            chunks = max((self._place() - self._start + _CHUNK - 1) // _CHUNK, 1)
            end = self._spooled.seek(0, 2)
            self._spooled.seek(min(self._start + chunks * _CHUNK, end))
            self._forget()
        count = super().write(text)
        self._send()
        return count

    def writelines(self, iterable: Iterable[str]) -> None:
        for part in iterable:
            self.write(part)

    def truncate(self, size: int | None = None) -> int:
        self._check()
        return self._spooled.truncate(self._place() if size is None else size)

# Bytes that stay in memory until there are more than `_most` of them.
class SpooledTemporaryFile(BufferedIOBase):
    def __init__(self, _most: int, mode: str, suffix: str | None, prefix: str | None, dir: StrPath | None) -> None:
        self._most = _most
        self._mode = mode
        self._suffix, self._prefix, self._dir = suffix, prefix, dir
        self._memory = BytesIO()
        self._file: BufferedRandom | None = None

    def __enter__(self) -> "SpooledTemporaryFile":
        if self.closed:
            raise ValueError("Cannot enter context with closed file")
        return self

    @property
    def closed(self) -> bool:
        return self._memory.closed if self._file is None else self._file.closed

    @property
    def mode(self) -> str:
        return self._mode if self._file is None else self._file.mode

    def rollover(self) -> None:
        if self._file is None:
            place = self._memory.tell()
            file = TemporaryFile("w+b", -1, None, None, self._suffix, self._prefix, self._dir)
            file.write(self._memory.getvalue())
            file.seek(place)
            self._memory.close()
            self._file = file

    def _is_full(self, place: int) -> bool:
        return self._file is None and 0 < self._most < place

    def write(self, s: bytes | bytearray) -> int:
        count = self._memory.write(s) if self._file is None else self._file.write(s)
        if self._is_full(self._memory.tell() if self._file is None else 0):
            self.rollover()
        return count

    def writelines(self, iterable: Iterable[bytes]) -> None:
        for part in iterable:
            self.write(part)

    def read(self, size: int | None = -1) -> bytes:
        return self._memory.read(size) if self._file is None else self._file.read(-1 if size is None else size)

    def read1(self, size: int = -1) -> bytes:
        return self._memory.read(size) if self._file is None else self._file.read1(size)

    def readline(self, size: int | None = -1) -> bytes:
        return self._memory.readline(size) if self._file is None else self._file.readline(-1 if size is None else size)

    def seek(self, target: int, whence: int = 0) -> int:
        return self._memory.seek(target, whence) if self._file is None else self._file.seek(target, whence)

    def tell(self) -> int:
        return self._memory.tell() if self._file is None else self._file.tell()

    def truncate(self, size: int | None = None) -> int:
        if size is not None and self._is_full(size):
            self.rollover()
        return self._memory.truncate(size) if self._file is None else self._file.truncate(size)

    def flush(self) -> None:
        if self._file is None:
            self._memory.flush()
        else:
            self._file.flush()

    def close(self) -> None:
        if self._file is None:
            self._memory.close()
        else:
            self._file.close()

    def fileno(self) -> int:
        self.rollover()
        return -1 if self._file is None else self._file.fileno()

    def isatty(self) -> bool:
        return False

    def readable(self) -> bool:
        return self._memory.readable() if self._file is None else self._file.readable()

    def writable(self) -> bool:
        return self._memory.writable() if self._file is None else self._file.writable()

    def seekable(self) -> bool:
        return self._memory.seekable() if self._file is None else self._file.seekable()

def SpooledTemporaryFile(
    max_size: int = 0,
    mode: Literal[
    "rb+", "r+b", "br+", "b+r", "+rb", "+br", "wb+", "w+b", "bw+", "b+w", "+wb", "+bw",
    "ab+", "a+b", "ba+", "b+a", "+ab", "+ba", "xb+", "x+b", "bx+", "b+x", "+xb", "+bx"
] = "w+b",
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    *,
    errors: str | None = None,
) -> SpooledTemporaryFile:
    return SpooledTemporaryFile(max_size, mode, suffix, prefix, dir)

def SpooledTemporaryFile(
    max_size: int,
    mode: Literal["r+", "+r", "w+", "+w", "a+", "+a", "x+", "+x"],
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    *,
    errors: str | None = None,
) -> _SpooledText:
    return _SpooledText(SpooledTemporaryFile(max_size, mode, suffix, prefix, dir), encoding, errors, newline)

def SpooledTemporaryFile(
    max_size: int = 0,
    *,
    mode: Literal["r+", "+r", "w+", "+w", "a+", "+a", "x+", "+x"],
    buffering: int = -1,
    encoding: str | None = None,
    newline: str | None = None,
    suffix: str | None = None,
    prefix: str | None = None,
    dir: StrPath | None = None,
    errors: str | None = None,
) -> _SpooledText:
    return _SpooledText(SpooledTemporaryFile(max_size, mode, suffix, prefix, dir), encoding, errors, newline)
