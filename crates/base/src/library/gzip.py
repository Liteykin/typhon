# Later: GzipFile.myfileobj main
# Files in the format of `gzip`: a header, data without anything around it, and a checksum.
import binascii
import os
import zlib
from io import BufferedIOBase, BytesIO, TextIOBase
from io import _BufferedFile, _error, _MadeFile, _opened, _text_over
from time import time
from typing import Literal, StrPath

def RefuseLater(allowed: bool, text: str) -> None: ...

FTEXT, FHCRC, FEXTRA, FNAME, FCOMMENT = 1, 2, 4, 8, 16
READ = "rb"
WRITE = "wb"
READ_BUFFER_SIZE = 131072

class BadGzipFile(OSError):
    __module__ = "gzip"

_SHORT = "Compressed file ended before the end-of-stream marker was reached"

class GzipFile(_MadeFile):
    def __init__(
        self, filename: StrPath | None = None, mode: str | None = None, compresslevel: int = 6,
        fileobj: BufferedIOBase | None = None, mtime: float | None = None,
    ) -> None:
        super().__init__()
        self._is_ready = False
        if mode is not None and ("t" in mode or "U" in mode):
            raise ValueError(f"Invalid mode: {mode!r}")
        kind = "rb"
        if mode:
            kind = mode if "b" in mode else mode + "b"
        elif isinstance(fileobj, _BufferedFile):
            kind = fileobj.mode
        if not kind.startswith(("r", "w", "a", "x")):
            raise ValueError(f"Invalid mode: {kind!r}")
        self.name = ""
        if filename is not None:
            self.name = filename
        elif isinstance(fileobj, _BufferedFile):
            self.name = fileobj.name
        self._is_reading = kind.startswith("r")
        self._mtime: int | None = None
        self._crc = 0
        self._size = 0
        self._is_open = False
        self._is_own = fileobj is None
        self._file: BufferedIOBase = _opened(filename, kind[0]) if fileobj is None else fileobj
        self._reader = zlib.decompressobj(-15)
        self._first = self._file.tell() if self._is_reading and self._file.seekable() else 0
        self._raw = b""
        # What of a header is read, for its checksum.
        self._noted = b""
        self._writer: zlib.Compress | None = None
        if not self._is_reading:
            self._writer = zlib.compressobj(compresslevel, 8, -15)
            self._write_header(compresslevel, mtime)
        # From here on, the object can end by itself.
        self._is_ready = True

    def __enter__(self) -> GzipFile:
        self._check()
        return self

    @property
    def mode(self) -> str:
        return "rb" if self._is_reading else "wb"

    @property
    def mtime(self) -> int | None:
        return self._mtime

    def _write_header(self, level: int, mtime: float | None) -> None:
        name = os.path.basename(self.name).removesuffix(".gz")
        packed = b""
        try:
            packed = name.encode("latin-1")
        except UnicodeEncodeError:
            pass
        moment = int(time() if mtime is None else mtime)
        kind = 2 if level == 9 else 4 if level == 1 else 0
        self._file.write(b"\x1f\x8b\x08" + (b"\x08" if packed else b"\0") + moment.to_bytes(4, "little"))
        self._file.write(bytes([kind, 255]) + (packed + b"\0" if packed else b""))

    def _exactly(self, count: int) -> bytes:
        while len(self._raw) < count:
            more = self._file.read(count - len(self._raw))
            if not more:
                raise EOFError(_SHORT)
            self._raw += more
        part = self._raw[:count]
        self._raw = self._raw[count:]
        self._noted += part
        return part

    # Reads what is before the data. Returns whether there is any.
    def _read_header(self) -> bool:
        if not self._raw:
            self._raw = self._file.read(2)
        elif len(self._raw) == 1:
            self._raw += self._file.read(1)
        if not self._raw:
            return False
        if self._raw[:2] != b"\x1f\x8b":
            raise BadGzipFile(f"Not a gzipped file ({self._raw[:2]!r})")
        self._noted = b""
        self._exactly(2)
        header = self._exactly(8)
        if header[0] != 8:
            raise BadGzipFile("Unknown compression method")
        flags = header[1]
        self._mtime = int.from_bytes(header[2:6], "little")
        if flags & 4:
            self._exactly(int.from_bytes(self._exactly(2), "little"))
        for flag in (8, 16):
            if flags & flag:
                while self._exactly(1) != b"\0":
                    pass
        if flags & 2:
            own = binascii.crc32(self._noted) & 0xFFFF
            given = int.from_bytes(self._exactly(2), "little")
            if own != given:
                raise BadGzipFile(f"Corrupted gzip header. Checksums do not match: {own:04x} != {given:04x}")
        return True

    def _more(self) -> bytes:
        while True:
            if self._is_open and self._reader.eof:
                self._raw = self._reader.unused_data
                self._is_open = False
                self._read_end()
            if not self._is_open:
                if not self._read_header():
                    return b""
                self._is_open = True
                self._reader = zlib.decompressobj(-15)
                self._crc = 0
                self._size = 0
            data = self._reader.unconsumed_tail or self._raw or self._file.read(131072)
            self._raw = b""
            part = self._reader.decompress(data, 131072)
            self._crc = binascii.crc32(part, self._crc)
            self._size += len(part)
            if part:
                return part
            if not data and not self._reader.eof:
                raise EOFError(_SHORT)

    def _read_end(self) -> None:
        crc = int.from_bytes(self._exactly(4), "little")
        size = int.from_bytes(self._exactly(4), "little")
        if crc != self._crc:
            raise BadGzipFile(f"CRC check failed {hex(crc)} != {hex(self._crc)}")
        if size != self._size & 0xFFFFFFFF:
            raise BadGzipFile("Incorrect length of data produced")
        # There can be zeros between two files.
        while True:
            self._raw = self._raw.lstrip(b"\0")
            if self._raw:
                return
            self._raw = self._file.read(512)
            if not self._raw:
                return

    def _restart(self) -> None:
        self._file.seek(self._first)
        self._raw = b""
        self._is_open = False

    def _check_reads(self, what: str) -> None:
        self._check()
        if not self._is_reading:
            raise _error(9, f"{what}() on write-only GzipFile object")

    def read(self, size: int | None = -1) -> bytes:
        self._check_reads("read")
        return super().read(size)

    def readline(self, size: int | None = -1) -> bytes:
        self._check_reads("readline")
        return super().readline(size)

    def readinto(self, buffer: bytearray, /) -> int:
        self._check_reads("readinto")
        return super().readinto(buffer)

    def readinto(self, buffer: memoryview, /) -> int:
        self._check_reads("readinto")
        return super().readinto(buffer)

    def readinto1(self, buffer: bytearray, /) -> int:
        self._check_reads("readinto1")
        return super().readinto1(buffer)

    def readinto1(self, buffer: memoryview, /) -> int:
        self._check_reads("readinto1")
        return super().readinto1(buffer)

    def write(self, data: bytes | bytearray) -> int:
        self._check()
        if self._writer is None:
            raise _error(9, "write() on read-only GzipFile object")
        self._file.write(self._writer.compress(data))
        self._crc = binascii.crc32(data, self._crc)
        self._size += len(data)
        self._place += len(data)
        return len(data)

    def seek(self, target: int, whence: int = 0) -> int:
        if self._is_reading:
            return super().seek(target, whence)
        self._check()
        if whence == 1:
            target += self._place
        elif whence != 0:
            raise ValueError("Seek from end not supported")
        if target < self._place:
            raise OSError("Negative seek in write mode")
        while self._place < target:
            self.write(bytes(min(target - self._place, 65536)))
        return self._place

    def seekable(self) -> bool:
        self._check()
        return True

    def rewind(self) -> None:
        self._check()
        if not self._is_reading:
            raise OSError("Can't rewind in write mode")
        self.seek(0)

    def flush(self, zlib_mode: int = 2) -> None:
        self._check()
        if self._writer is not None:
            self._file.write(self._writer.flush(zlib_mode))
            self._file.flush()

    def fileno(self) -> int:
        self._check()
        return self._file.fileno()

    def close(self) -> None:
        if self._is_closed:
            return
        try:
            if self._writer is not None:
                self._file.write(self._writer.flush())
                self._file.write(self._crc.to_bytes(4, "little") + (self._size & 0xFFFFFFFF).to_bytes(4, "little"))
        finally:
            self._is_closed = True
            if self._is_own:
                self._file.close()

    # This runs when nobody needs the file any more.
    def _give_up(self) -> None:
        if not self._is_ready:
            return
        try:
            self.close()
        except (OSError, ValueError):
            pass

def open(
    filename: StrPath | BufferedIOBase, mode: Literal["rt", "wt", "at", "xt", "tr", "tw", "ta", "tx"],
    compresslevel: int = 6, encoding: str | None = None, errors: str | None = None, newline: str | None = None,
) -> TextIOBase:
    file = GzipFile(filename, mode.replace("t", ""), compresslevel) if isinstance(filename, str) else GzipFile(
        None, mode.replace("t", ""), compresslevel, filename
    )
    return _text_over(file, file.name, encoding, errors, newline)

def open(
    filename: StrPath | BufferedIOBase, mode: str = "rb", compresslevel: int = 6, encoding: str | None = None,
    errors: str | None = None, newline: str | None = None,
) -> GzipFile:
    RefuseLater("t" not in mode or "b" in mode, "a mode for text that is only known while the program runs is not supported yet")
    if "t" in mode:
        raise ValueError(f"Invalid mode: {mode!r}")
    for name, value in (("encoding", encoding), ("errors", errors), ("newline", newline)):
        if value is not None:
            raise ValueError(f"Argument '{name}' not supported in binary mode")
    if isinstance(filename, str):
        return GzipFile(filename, mode, compresslevel)
    return GzipFile(None, mode, compresslevel, filename)

def compress(data: bytes | bytearray, compresslevel: int = 6, *, mtime: float | None = 0.0) -> bytes:
    packed = bytearray(zlib.compress(data, compresslevel, 31))
    packed[4:8] = int(time() if mtime is None else mtime).to_bytes(4, "little")
    packed[9] = 255
    return bytes(packed)

def decompress(data: bytes | bytearray) -> bytes:
    file = GzipFile(None, "rb", 6, BytesIO(bytes(data)))
    return file.read()
