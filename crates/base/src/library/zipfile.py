# Later: CompleteDirs LZMACompressor PyZipFile main ZipInfo.FileHeader ZipExtFile(close_fileobj) ZipExtFile(fileobj) ZipExtFile(mode) ZipExtFile(pwd) ZipExtFile(zipinfo) read(n) readline(limit) seek(offset)
# Archives in the format of ZIP.
import os
import posixpath
import sys
import zlib
from binascii import crc32
from bz2 import BZ2Compressor, BZ2Decompressor
from io import BufferedIOBase, TextIOBase, _MadeFile, open as _open_file
from lzma import LZMADecompressor
from stat import filemode
from time import localtime
from typing import Iterable, Literal, StrPath
from warnings import _show_from
def RefuseLater(allowed: bool, text: str) -> None: ...

class BadZipFile(Exception):
    __module__ = "zipfile"

class LargeZipFile(Exception):
    __module__ = "zipfile"

error = BadZipFile
BadZipfile = BadZipFile

ZIP64_LIMIT = (1 << 31) - 1
ZIP_FILECOUNT_LIMIT = (1 << 16) - 1
ZIP_MAX_COMMENT = (1 << 16) - 1
ZIP_STORED = 0
ZIP_DEFLATED = 8
ZIP_BZIP2 = 12
ZIP_LZMA = 14
ZIP_ZSTANDARD = 93
DEFAULT_VERSION = 20
ZIP64_VERSION = 45
BZIP2_VERSION = 46
LZMA_VERSION = 63
ZSTANDARD_VERSION = 63
MAX_EXTRACT_VERSION = 63

# The parts of an archive: how `struct` reads each, how long it is and how it starts.
structFileHeader = "<4s2B4HL2L2H"
structCentralDir = "<4s4B4HL2L5H2L"
structEndArchive = b"<4s4H2LH"
structEndArchive64 = "<4sQ2H2L4Q"
structEndArchive64Locator = "<4sLQL"
sizeFileHeader, sizeCentralDir, sizeEndCentDir, sizeEndCentDir64, sizeEndCentDir64Locator = 30, 46, 22, 56, 20
stringFileHeader = b"PK\3\4"
stringCentralDir = b"PK\1\2"
stringEndArchive = b"PK\5\6"
stringEndArchive64 = b"PK\6\6"
stringEndArchive64Locator = b"PK\6\7"

compressor_names = {
    0: "store", 1: "shrink", 2: "reduce", 3: "reduce", 4: "reduce", 5: "reduce", 6: "implode", 7: "tokenize",
    8: "deflate", 9: "deflate64", 10: "implode", 12: "bzip2", 14: "lzma", 18: "terse", 19: "lz77", 93: "zstd",
    97: "wavpack", 98: "ppmd",
}

# Bits of the flags of an entry.
_ENCRYPTED = 1
_LATER_SIZES = 8
_UTF_8 = 0x800
# What a number of 32 bits says if the real one is too large for it.
_ELSEWHERE = 0xFFFFFFFF

def _number(data: bytes, at: int, size: int) -> int:
    return int.from_bytes(data[at:at + size], "little")

def _packed(*values: tuple[int, int]) -> bytes:
    return b"".join([value.to_bytes(size, "little") for value, size in values])

def _check_method(method: int) -> None:
    if method not in (ZIP_STORED, ZIP_DEFLATED, ZIP_BZIP2, ZIP_LZMA, ZIP_ZSTANDARD):
        raise NotImplementedError("That compression method is not supported")
    RefuseLater(method != ZIP_ZSTANDARD, "the format of `zstd` is not supported yet")

class ZipInfo:
    __module__ = "zipfile"

    def __init__(
        self, filename: str = "NoName", date_time: tuple[int, int, int, int, int, int] = (1980, 1, 1, 0, 0, 0)
    ) -> None:
        self.orig_filename = filename
        self.filename = filename.split("\0")[0].replace(os.sep, "/")
        self.date_time = date_time
        if date_time[0] < 1980:
            raise ValueError("ZIP does not support timestamps before 1980")
        self.compress_type = ZIP_STORED
        self.compress_level: int | None = None
        self.comment = b""
        self.extra = b""
        self.create_system = 0 if os.name == "nt" else 3
        self.create_version = DEFAULT_VERSION
        self.extract_version = DEFAULT_VERSION
        self.reserved = 0
        self.flag_bits = 0
        self.volume = 0
        self.internal_attr = 0
        self.external_attr = 0
        self.compress_size = 0
        self.file_size = 0
        self.header_offset = 0
        self.CRC = 0
        self._raw_time = 0
        # Where the next entry or the list of all entries starts.
        self._end = -1

    def __repr__(self) -> str:
        text = f"<ZipInfo filename={self.filename!r}"
        if self.compress_type != ZIP_STORED:
            text += f" compress_type={compressor_names.get(self.compress_type, str(self.compress_type))}"
        if self.external_attr >> 16:
            text += f" filemode={filemode(self.external_attr >> 16)!r}"
        if self.external_attr & 0xFFFF:
            text += f" external_attr={self.external_attr & 0xFFFF:#x}"
        if not self.is_dir() or self.file_size:
            text += f" file_size={self.file_size}"
        is_other = self.compress_type != ZIP_STORED or self.file_size != self.compress_size
        if (not self.is_dir() or self.compress_size) and is_other:
            text += f" compress_size={self.compress_size}"
        return text + ">"

    def is_dir(self) -> bool:
        return self.filename.endswith("/")

    @classmethod
    def from_file(cls, filename: StrPath, arcname: str | None = None, *, strict_timestamps: bool = True) -> "ZipInfo":
        found = os.stat(filename)
        year, month, day, hour, minute, second = tuple(localtime(found.st_mtime))[:6]
        moment = (year, month, day, hour, minute, second)
        if not strict_timestamps and year < 1980:
            moment = (1980, 1, 1, 0, 0, 0)
        elif not strict_timestamps and year > 2107:
            moment = (2107, 12, 31, 23, 59, 59)
        is_folder = os.path.isdir(filename)
        name = os.path.normpath(os.path.splitdrive(filename if arcname is None else arcname)[1]).lstrip("/" + os.sep)
        made = ZipInfo(name + "/" if is_folder else name, moment)
        made.external_attr = (found.st_mode & 0xFFFF) << 16
        if is_folder:
            made.external_attr |= 0x10
        else:
            made.file_size = found.st_size
        return made

    # The name in bytes. A flag says when it isn't ASCII.
    def _name(self) -> bytes:
        self.flag_bits &= ~_UTF_8
        if not self.filename.isascii():
            self.flag_bits |= _UTF_8
        return self.filename.encode()

    def _version(self) -> int:
        return {ZIP_BZIP2: BZIP2_VERSION, ZIP_LZMA: LZMA_VERSION}.get(self.compress_type, 0)

    # What the headers in front of the data and in the list of all entries have in common.
    def _shared(self, is_large: bool) -> bytes:
        year, month, day, hour, minute, second = self.date_time
        date = (year - 1980) << 9 | month << 5 | day
        time = hour << 11 | minute << 5 | second // 2
        RefuseLater(0 <= date <= 65535, "a year after 2107 in an archive is not supported yet")
        has_sizes = not self.flag_bits & _LATER_SIZES
        return _packed(
            (self.extract_version, 1), (self.reserved, 1), (self.flag_bits, 2), (self.compress_type, 2), (time, 2),
            (date, 2), (self.CRC if has_sizes else 0, 4),
            (_ELSEWHERE if is_large else self.compress_size if has_sizes else 0, 4),
            (_ELSEWHERE if is_large else self.file_size if has_sizes else 0, 4),
        )

    def _header(self, is_large: bool) -> bytes:
        name = self._name()
        extra = self.extra
        if is_large:
            extra += _packed((1, 2), (16, 2), (self.file_size, 8), (self.compress_size, 8))
        version = max(self._version(), ZIP64_VERSION if is_large else 0)
        self.extract_version = max(version, self.extract_version)
        self.create_version = max(version, self.create_version)
        sizes = _packed((len(name), 2), (len(extra), 2))
        return b"PK\3\4" + self._shared(is_large) + sizes + name + extra

    # The entry in the list at the end of the archive.
    def _entry(self) -> bytes:
        name = self._name()
        self.extract_version = max(self._version(), self.extract_version)
        self.create_version = max(self._version(), self.create_version)
        later = self.flag_bits & _LATER_SIZES
        self.flag_bits &= ~_LATER_SIZES
        shared = bytearray(self._shared(False))
        self.flag_bits |= later
        shared[2:4] = self.flag_bits.to_bytes(2, "little")
        rest = _packed(
            (len(name), 2), (len(self.extra), 2), (len(self.comment), 2), (0, 2), (self.internal_attr, 2),
            (self.external_attr, 4), (self.header_offset, 4),
        )
        start = b"PK\1\2" + _packed((self.create_version, 1), (self.create_system, 1))
        return start + bytes(shared) + rest + name + self.extra + self.comment

    # Reads what other programs add to an entry: numbers that are too large for their usual place,
    # and names in UTF-8.
    def _read_extra(self, name: bytes) -> None:
        extra = self.extra
        while len(extra) >= 4:
            kind = _number(extra, 0, 2)
            size = _number(extra, 2, 2)
            if size + 4 > len(extra):
                raise BadZipFile(f"Corrupt extra field {kind:04x} (size={size})")
            data = extra[4:size + 4]
            if kind == 1:
                self._read_large(data)
            elif kind == 0x7075:
                if len(data) < 5:
                    raise BadZipFile("Corrupt unicode path extra field (0x7075)")
                if data[0] == 1 and _number(data, 1, 4) == crc32(name):
                    try:
                        better = data[5:].decode()
                    except UnicodeDecodeError:
                        raise BadZipFile("Corrupt unicode path extra field (0x7075): invalid utf-8 bytes") from None
                    if better:
                        self.filename = better.split("\0")[0]
                    else:
                        text = "Empty unicode path extra field (0x7075)"
                        _show_from(UserWarning(text), "zipfile")
            extra = extra[size + 4:]

    def _read_large(self, data: bytes) -> None:
        wanted = "File size"
        at = 0
        if self.file_size in (0xFFFFFFFFFFFFFFFF, _ELSEWHERE):
            self.file_size = self._large(data, at, "File size")
            at += 8
        if self.compress_size == _ELSEWHERE:
            self.compress_size = self._large(data, at, "Compress size")
            at += 8
        if self.header_offset == _ELSEWHERE:
            self.header_offset = self._large(data, at, "Header offset")

    def _large(self, data: bytes, at: int, what: str) -> int:
        if at + 8 > len(data):
            raise BadZipFile(f"Corrupt zip64 extra field. {what} not found.")
        return _number(data, at, 8)

# The older way to encrypt, with three numbers that change with each byte.
class _Decrypter:
    def __init__(self, password: bytes) -> None:
        self._first = 0x12345678
        self._second = 0x23456789
        self._third = 0x34567890
        for byte in password:
            self._update(byte)

    def _update(self, byte: int) -> None:
        self._first = ~crc32(bytes([byte]), ~self._first & _ELSEWHERE) & _ELSEWHERE
        self._second = ((self._second + (self._first & 0xFF)) * 134775813 + 1) & _ELSEWHERE
        self._third = ~crc32(bytes([self._second >> 24]), ~self._third & _ELSEWHERE) & _ELSEWHERE

    def read(self, data: bytes) -> bytes:
        plain = bytearray()
        for byte in data:
            key = self._third | 2
            byte ^= key * (key ^ 1) >> 8 & 0xFF
            self._update(byte)
            plain.append(byte)
        return bytes(plain)

# The file of an archive, which closes when nobody uses it any more.
class _Shared:
    def __init__(self, file: BufferedIOBase, is_own: bool) -> None:
        self.file = file
        self.users = 1
        self._is_own = is_own

    def release(self) -> None:
        self.users -= 1
        if not self.users and self._is_own:
            self.file.close()

class ZipExtFile(_MadeFile):
    __module__ = "zipfile"

    def __init__(self, shared: _Shared, info: ZipInfo, start: int, key: _Decrypter | None) -> None:
        super().__init__()
        self._is_ready = False
        shared.users += 1
        self._shared = shared
        self._info = info
        self.name = info.filename
        self.mode = "rb"
        self.newlines: bytes | None = None
        self._start = start
        self._key = key
        # An encrypted file starts with 12 bytes that were read before.
        self._first = 0 if key is None else 12
        self._raw_at = self._first
        self._left = 0
        self._crc = 0
        self._is_over = False
        self._inflater: zlib.Decompress | None = None
        self._bz2: BZ2Decompressor | None = None
        self._lzma: LZMADecompressor | None = None
        self._restart()
        self._is_ready = True

    def _restart(self) -> None:
        info = self._info
        RefuseLater(self._raw_at == self._first or self._key is None, "going back in an encrypted file is not supported yet")
        self._raw_at = self._first
        self._left = info.file_size
        self._crc = 0
        self._is_over = False
        if info.compress_type == ZIP_DEFLATED:
            self._inflater = zlib.decompressobj(-15)
        elif info.compress_type == ZIP_BZIP2:
            self._bz2 = BZ2Decompressor()
        elif info.compress_type == ZIP_LZMA:
            self._lzma = LZMADecompressor(2)

    def _raw(self, most: int) -> bytes:
        size = min(most, self._info.compress_size - self._raw_at)
        if size <= 0:
            return b""
        if self._shared.file.tell() != self._start + self._raw_at:
            self._shared.file.seek(self._start + self._raw_at)
        data = self._shared.file.read(size)
        if not data:
            raise EOFError
        self._raw_at += len(data)
        return data if self._key is None else self._key.read(data)

    def _more(self) -> bytes:
        while not self._is_over:
            part = b""
            is_over = False
            if self._inflater is not None:
                data = self._inflater.unconsumed_tail or self._raw(4096)
                part = self._inflater.decompress(data, 65536)
                is_all = self._raw_at >= self._info.compress_size and not self._inflater.unconsumed_tail
                is_over = self._inflater.eof or is_all
                if is_over:
                    part += self._inflater.flush()
            elif self._bz2 is not None:
                part = self._bz2.decompress(self._raw(4096))
                is_over = self._bz2.eof or self._raw_at >= self._info.compress_size
            elif self._lzma is not None:
                part = self._lzma.decompress(self._lzma_header() if self._raw_at == self._first else self._raw(4096))
                is_over = self._lzma.eof or self._raw_at >= self._info.compress_size
            else:
                part = self._raw(4096)
                is_over = self._raw_at >= self._info.compress_size
            part = part[:self._left]
            self._left -= len(part)
            self._crc = crc32(part, self._crc)
            self._is_over = is_over or self._left <= 0
            if self._is_over and self._crc != self._info.CRC:
                raise BadZipFile(f"Bad CRC-32 for file {self.name!r}")
            if part:
                return part
        return b""

    # The start of the data, as it is in a file of its own.
    def _lzma_header(self) -> bytes:
        start = self._raw(4)
        properties = self._raw(_number(start, 2, 2))
        size = _ELSEWHERE << 32 | _ELSEWHERE if self._info.flag_bits & 2 else self._info.file_size
        return properties + size.to_bytes(8, "little")

    def __repr__(self) -> str:
        if self._is_closed:
            return "<zipfile.ZipExtFile [closed]>"
        method = self._info.compress_type
        shown = f" compress_type={compressor_names[method]}" if method != ZIP_STORED else ""
        return f"<zipfile.ZipExtFile name={self.name!r}{shown}>"

    def __enter__(self) -> "ZipExtFile":
        self._check()
        return self

    def _check(self) -> None:
        if self._is_closed:
            raise ValueError("I/O operation on closed file.")

    def _check_open(self, what: str) -> None:
        if self._is_closed:
            raise ValueError(f"{what} closed file.")

    def read(self, size: int | None = -1) -> bytes:
        self._check_open("read from")
        return super().read(size)

    def read1(self, n: int | None = -1) -> bytes:
        self._check_open("read from")
        if n == 0 or not self._has():
            return b""
        most = len(self._data) - self._at
        return super().read(most if n is None or n < 0 else min(n, most))

    def readline(self, size: int | None = -1) -> bytes:
        self._check_open("read from")
        return super().readline(size)

    def peek(self, n: int = 1) -> bytes:
        self._check_open("read from")
        return self._data[self._at:] if self._has() else b""

    def tell(self) -> int:
        self._check_open("tell on")
        return self._place

    def seek(self, target: int, whence: int = 0) -> int:
        self._check_open("seek on")
        if not 0 <= whence <= 2:
            raise ValueError("whence must be os.SEEK_SET (0), os.SEEK_CUR (1), or os.SEEK_END (2)")
        if whence == 1:
            target += self._place
        elif whence == 2:
            target += self._info.file_size
        return self._skip(min(max(target, 0), self._info.file_size))

    def seekable(self) -> bool:
        self._check()
        return self._shared.file.seekable()

    def close(self) -> None:
        if not self._is_closed:
            self._is_closed = True
            self._shared.release()

    # This runs when nobody needs the file any more.
    def _give_up(self) -> None:
        if not self._is_ready:
            return
        try:
            self.close()
        except OSError:
            pass

class _ZipWriteFile(BufferedIOBase):
    __module__ = "zipfile"

    def __init__(self, archive: "ZipFile", file: BufferedIOBase, info: ZipInfo, is_large: bool) -> None:
        self._is_ready = False
        self._archive: ZipFile | None = archive
        self._file = file
        self._info = info
        self._is_large = is_large
        self._size = 0
        self._packed = 0
        self._crc = 0
        self._deflater: zlib.Compress | None = None
        self._bz2: BZ2Compressor | None = None
        level = info.compress_level
        if info.compress_type == ZIP_DEFLATED:
            self._deflater = zlib.compressobj(-1 if level is None else level, 8, -15)
        elif info.compress_type == ZIP_BZIP2:
            self._bz2 = BZ2Compressor(9 if level is None else level)
        # From here on, the object can end by itself.
        self._is_ready = True

    @property
    def name(self) -> str:
        return self._info.filename

    @property
    def mode(self) -> str:
        return "wb"

    @property
    def closed(self) -> bool:
        return self._archive is None

    def __enter__(self) -> "_ZipWriteFile":
        self._check()
        return self

    def writable(self) -> bool:
        return True

    def _write_raw(self, data: bytes) -> None:
        self._file.write(data)
        self._packed += len(data)

    def write(self, buffer: bytes | bytearray) -> int:
        self._check()
        data = bytes(buffer)
        self._size += len(data)
        self._crc = crc32(data, self._crc)
        if self._deflater is not None:
            data = self._deflater.compress(data)
        elif self._bz2 is not None:
            data = self._bz2.compress(data)
        self._write_raw(data)
        return len(buffer)

    def close(self) -> None:
        archive = self._archive
        if archive is None:
            return
        self._archive = None
        if self._deflater is not None:
            self._write_raw(self._deflater.flush())
        elif self._bz2 is not None:
            self._write_raw(self._bz2.flush())
        info = self._info
        info.compress_size = self._packed
        info.CRC = self._crc
        info.file_size = self._size
        archive._end_writing(info, self._is_large)

    def _give_up(self) -> None:
        if not self._is_ready:
            return
        try:
            self.close()
        except (OSError, RuntimeError):
            pass

# How the list of all entries is found: its place and size as the archive says, where it ends
# really, the number of entries and the comment.
def _find_end(file: BufferedIOBase) -> tuple[int, int, int, int, bytes] | None:
    size = file.seek(0, 2)
    start = max(size - 22, 0)
    file.seek(start)
    data = file.read()
    if len(data) < 22 or not data.startswith(b"PK\5\6") or data[-2:] != b"\0\0":
        # There can be a comment after it.
        start = max(size - ZIP_MAX_COMMENT - 22, 0)
        file.seek(start)
        data = file.read(ZIP_MAX_COMMENT + 22)
        at = data.rfind(b"PK\5\6")
        if at < 0 or len(data) < at + 22:
            return None
        start += at
        data = data[at:]
    comment = data[22:22 + _number(data, 20, 2)]
    count, length, place = _number(data, 10, 2), _number(data, 12, 4), _number(data, 16, 4)
    if start >= 20:
        file.seek(start - 20)
        locator = file.read(20)
        if locator.startswith(b"PK\6\7"):
            if _number(locator, 4, 4) != 0 or _number(locator, 16, 4) > 1:
                raise BadZipFile("zipfiles that span multiple disks are not supported")
            end = _find_large_end(file, start - 20, _number(locator, 8, 8))
            return _number(end, 48, 8), _number(end, 40, 8), start - 20 - len(end), _number(end, 32, 8), comment
    return place, length, start, count, comment

# The same for an archive with larger numbers. There can be something in front of the archive.
def _find_large_end(file: BufferedIOBase, limit: int, place: int) -> bytes:
    for start in (place, limit - 56):
        if 0 <= start <= limit - 56:
            file.seek(start)
            data = file.read(56)
            if data.startswith(b"PK\6\6"):
                RefuseLater(_number(data, 4, 8) == 44 and start + 56 == limit, "an archive with more data at its end is not supported yet")
                return data
    raise BadZipFile("Zip64 end of central directory record not found")

class ZipFile:
    __module__ = "zipfile"

    def __init__(
        self, file: StrPath | BufferedIOBase, mode: str = "r", compression: int = ZIP_STORED, allowZip64: bool = True,
        compresslevel: int | None = None, *, strict_timestamps: bool = True, metadata_encoding: str | None = None,
    ) -> None:
        self._shared: _Shared | None = None
        self._is_ready = False
        self.filename: str | None = None
        self.mode = mode
        self.debug = 0
        if mode not in ("r", "w", "x", "a"):
            raise ValueError("ZipFile requires mode 'r', 'w', 'x', or 'a'")
        _check_method(compression)
        self.NameToInfo: dict[str, ZipInfo] = {}
        self.filelist: list[ZipInfo] = []
        self.compression = compression
        self.compresslevel = compresslevel
        self.pwd: bytes | None = None
        self.start_dir = 0
        self._comment = b""
        self._is_strict = strict_timestamps
        self._encoding = metadata_encoding or "cp437"
        self._can_seek = True
        self._is_writing = False
        self._is_changed = False
        self._has_folders = False
        self._names: dict[str, bool] = {}
        if metadata_encoding and mode != "r":
            raise ValueError("metadata_encoding is only supported for reading files")
        if isinstance(file, str):
            self.filename = file
            self._shared = _Shared(self._open(file, mode), True)
        else:
            self._shared = _Shared(file, False)
        is_done = False
        try:
            self._begin(self._shared.file)
            is_done = True
        finally:
            if not is_done and self._shared is not None:
                self._shared.release()
                self._shared = None
        self._is_ready = True

    def _open(self, file: str, mode: str) -> BufferedIOBase:
        if mode == "r":
            return _open_file(file, "rb")
        if mode == "w":
            return _open_file(file, "w+b")
        if mode == "x":
            return _open_file(file, "x+b")
        try:
            return _open_file(file, "r+b")
        except OSError:
            return _open_file(file, "w+b")

    def _begin(self, file: BufferedIOBase) -> None:
        if self.mode == "r":
            self._read_entries(file)
        elif self.mode == "a":
            try:
                self._read_entries(file)
                file.seek(self.start_dir)
            except BadZipFile:
                self.start_dir = file.seek(0, 2)
                self._is_changed = True
        else:
            self._is_changed = True
            self._can_seek = file.seekable()
            self.start_dir = file.tell() if self._can_seek else 0

    def _read_entries(self, file: BufferedIOBase) -> None:
        try:
            found = _find_end(file)
        except OSError:
            raise BadZipFile("File is not a zip file") from None
        if found is None:
            raise BadZipFile("File is not a zip file")
        place, size, end, count, self._comment = found
        # Something can be in front of the archive.
        before = end - size - place
        self.start_dir = place + before
        if self.start_dir < 0:
            raise BadZipFile("Bad offset for central directory")
        file.seek(self.start_dir)
        data = file.read(size)
        at = 0
        while at < size:
            entry = data[at:at + 46]
            if len(entry) != 46:
                raise BadZipFile("Truncated central directory")
            if not entry.startswith(b"PK\1\2"):
                raise BadZipFile("Bad magic number for central directory")
            at += 46 + self._read_entry(entry, data[at + 46:at + 46 + 3 * 65535], before)
        after = self.start_dir
        for info in sorted(self.filelist, key=lambda info: info.header_offset, reverse=True):
            info._end = after
            after = info.header_offset

    def _read_entry(self, entry: bytes, rest: bytes, before: int) -> int:
        sizes = (_number(entry, 28, 2), _number(entry, 30, 2), _number(entry, 32, 2))
        name = rest[:sizes[0]]
        flags = _number(entry, 8, 2)
        filename = name.decode("utf-8" if flags & _UTF_8 else self._encoding)
        date, time = _number(entry, 14, 2), _number(entry, 12, 2)
        info = ZipInfo(filename)
        info.date_time = (
            (date >> 9) + 1980, date >> 5 & 15, date & 31, time >> 11, time >> 5 & 63, (time & 31) * 2
        )
        info._raw_time = time
        info.extra = rest[sizes[0]:sizes[0] + sizes[1]]
        info.comment = rest[sizes[0] + sizes[1]:sizes[0] + sizes[1] + sizes[2]]
        info.header_offset = _number(entry, 42, 4)
        info.create_version, info.create_system = entry[4], entry[5]
        info.extract_version, info.reserved = entry[6], entry[7]
        if info.extract_version > MAX_EXTRACT_VERSION:
            raise NotImplementedError(f"zip file version {info.extract_version / 10:.1f}")
        info.flag_bits = flags
        info.compress_type = _number(entry, 10, 2)
        info.CRC = _number(entry, 16, 4)
        info.compress_size = _number(entry, 20, 4)
        info.file_size = _number(entry, 24, 4)
        info.volume = _number(entry, 34, 2)
        info.internal_attr = _number(entry, 36, 2)
        info.external_attr = _number(entry, 38, 4)
        info._read_extra(name)
        info.header_offset += before
        self.filelist.append(info)
        self.NameToInfo[info.filename] = info
        return sizes[0] + sizes[1] + sizes[2]

    @property
    def fp(self) -> BufferedIOBase | None:
        return self._shared.file if self._shared is not None else None

    @property
    def comment(self) -> bytes:
        return self._comment

    @comment.setter
    def comment(self, comment: bytes) -> None:
        if len(comment) > ZIP_MAX_COMMENT:
            text = f"Archive comment is too long; truncating to {ZIP_MAX_COMMENT} bytes"
            _show_from(UserWarning(text), "zipfile")
            comment = comment[:ZIP_MAX_COMMENT]
        self._comment = comment
        self._is_changed = True

    def __enter__(self) -> "ZipFile":
        return self

    def __exit__(self, type: type[BaseException] | None, value: BaseException | None, traceback: object) -> None:
        self.close()

    def __repr__(self) -> str:
        if self._shared is None:
            return f"<{self._class_name()} [closed]>"
        file = self._shared.file
        shown = f"file=<_io.{type(file).__name__} object at {id(file):#x}>"
        if self.filename is not None:
            shown = f"filename={self.filename!r}"
        return f"<{self._class_name()} {shown} mode={self.mode!r}>"

    # Python changes the class of an archive that a `Path` was made of.
    def _class_name(self) -> str:
        if not self._has_folders:
            return "zipfile.ZipFile"
        return "zipfile._path.FastLookup" if self.mode == "r" else "zipfile._path.CompleteDirs"

    # From now on all folders have names, also those that are only a part of other names.
    def _add_folders(self) -> None:
        self._has_folders = True

    def namelist(self) -> list[str]:
        names = [info.filename for info in self.filelist]
        if self._has_folders:
            names += [name for name in self._all_names() if name not in self.NameToInfo]
        return names

    def _all_names(self) -> dict[str, bool]:
        if not self._names or self.mode != "r":
            names = {info.filename: True for info in self.filelist}
            for name in list(names):
                folder = posixpath.dirname(name.rstrip("/"))
                while folder.rstrip("/"):
                    names.setdefault(folder + "/", True)
                    folder = posixpath.dirname(folder)
            self._names = names
        return self._names

    def infolist(self) -> list[ZipInfo]:
        return self.filelist

    def getinfo(self, name: str) -> ZipInfo:
        info = self.NameToInfo.get(name)
        if info is None:
            if self._has_folders and name.endswith("/") and name in self._all_names():
                return ZipInfo(name)
            raise KeyError(f"There is no item named {name!r} in the archive")
        return info

    def printdir(self, file: TextIOBase | None = None) -> None:
        target = sys.stdout if file is None else file
        print(f"{'File Name':<46s} {'Modified    ':>19s} {'Size':>12s}", file=target)
        for info in self.filelist:
            year, month, day, hour, minute, second = info.date_time
            date = f"{year}-{month:02d}-{day:02d} {hour:02d}:{minute:02d}:{second:02d}"
            print(f"{info.filename:<46s} {date} {info.file_size:12d}", file=target)

    def testzip(self) -> str | None:
        for info in self.filelist:
            try:
                with self._reading(info, None) as file:
                    while file.read(1 << 20):
                        pass
            except BadZipFile:
                return info.filename
        return None

    def setpassword(self, pwd: bytes | None) -> None:
        self.pwd = pwd or None

    def read(self, name: str | ZipInfo, pwd: bytes | None = None) -> bytes:
        with self._reading(name, pwd) as file:
            return file.read()

    def open(
        self, name: str | ZipInfo, mode: Literal["w"], pwd: bytes | None = None, *, force_zip64: bool = False
    ) -> _ZipWriteFile:
        self._check_use()
        if isinstance(name, ZipInfo):
            return self._writing(name, force_zip64)
        info = ZipInfo(name)
        info.compress_type = self.compression
        info.compress_level = self.compresslevel
        return self._writing(info, force_zip64)

    def open(
        self, name: str | ZipInfo, mode: str = "r", pwd: bytes | None = None, *, force_zip64: bool = False
    ) -> ZipExtFile:
        if mode not in ("r", "w"):
            raise ValueError('open() requires mode "r" or "w"')
        RefuseLater(mode == "r", "a mode for `open` that is only known while the program runs is not supported yet")
        return self._reading(name, pwd)

    def _check_use(self) -> _Shared:
        if self._shared is None:
            raise ValueError("Attempt to use ZIP archive that was already closed")
        return self._shared

    def _reading(self, name: str | ZipInfo, pwd: bytes | None) -> ZipExtFile:
        shared = self._check_use()
        info = name if isinstance(name, ZipInfo) else self.getinfo(name)
        if self._is_writing:
            text = "Can't read from the ZIP file while there is an open writing handle on it."
            raise ValueError(text + " Close the writing handle before trying to read.")
        file = shared.file
        file.seek(info.header_offset)
        header = file.read(30)
        if len(header) != 30:
            raise BadZipFile("Truncated file header")
        if not header.startswith(b"PK\3\4"):
            raise BadZipFile("Bad magic number for file header")
        name_there = file.read(_number(header, 26, 2))
        start = info.header_offset + 30 + _number(header, 26, 2) + _number(header, 28, 2)
        if info.flag_bits & 0x20:
            raise NotImplementedError("compressed patched data (flag bit 5)")
        if info.flag_bits & 0x40:
            raise NotImplementedError("strong encryption (flag bit 6)")
        if name_there.decode("utf-8" if _number(header, 6, 2) & _UTF_8 else self._encoding) != info.orig_filename:
            raise BadZipFile(f"File name in directory {info.orig_filename!r} and header {name_there!r} differ.")
        method = _number(header, 8, 2)
        if method != info.compress_type:
            places = f"the central directory ({info.compress_type}) and the local file header ({method})"
            raise BadZipFile(f"Compression method for {info.orig_filename!r} differs between {places}.")
        if info._end >= 0 and start + info.compress_size > info._end:
            text = f"Overlapped entries: {info.orig_filename!r} (possible zip bomb)"
            if info._end != info.header_offset:
                raise BadZipFile(text)
            _show_from(UserWarning(text), "zipfile")
        key: _Decrypter | None = None
        if info.flag_bits & _ENCRYPTED:
            password = pwd or self.pwd
            if not password:
                shown = repr(name) if isinstance(name, str) else repr(info)
                raise RuntimeError(f"File {shown} is encrypted, password required for extraction")
            key = _Decrypter(password)
            file.seek(start)
            first = key.read(file.read(12))
            wanted = info._raw_time >> 8 & 0xFF if info.flag_bits & _LATER_SIZES else info.CRC >> 24 & 0xFF
            if first[11] != wanted:
                raise RuntimeError(f"Bad password for file {info.orig_filename!r}")
        _check_method(info.compress_type)
        return ZipExtFile(shared, info, start, key)

    def extract(self, member: str | ZipInfo, path: StrPath | None = None, pwd: bytes | None = None) -> str:
        info = member if isinstance(member, ZipInfo) else self.getinfo(member)
        # The names can't lead out of the folder.
        _, _, name = os.path.splitroot(info.filename.replace("/", os.sep))
        parts = [part for part in name.split(os.sep) if part not in ("", ".", "..")]
        if os.name == "nt":
            letters = ["".join(["_" if letter in ':<>|"?*' else letter for letter in part]) for part in parts]
            parts = [part.rstrip(" .") for part in letters if part.rstrip(" .")]
        if not parts and not info.is_dir():
            raise ValueError("Empty filename.")
        target = os.path.normpath(os.path.join(os.getcwd() if path is None else path, os.sep.join(parts)))
        folder = os.path.dirname(target)
        if folder and not os.path.exists(folder):
            os.makedirs(folder, exist_ok=True)
        if info.is_dir():
            if not os.path.isdir(target):
                os.mkdir(target)
            return target
        with self._reading(info, pwd) as source, _open_file(target, "wb") as file:
            data = source.read(65536)
            while data:
                file.write(data)
                data = source.read(65536)
        return target

    def extractall(
        self, path: StrPath | None = None, members: Iterable[str] | None = None, pwd: bytes | None = None
    ) -> None:
        for name in self.namelist() if members is None else members:
            self.extract(name, path, pwd)

    def extractall(self, path: StrPath | None, members: Iterable[ZipInfo], pwd: bytes | None = None) -> None:
        for info in members:
            self.extract(info, path, pwd)

    def _check_write(self, info: ZipInfo) -> None:
        if info.filename in self.NameToInfo:
            _show_from(UserWarning(f"Duplicate name: {info.filename!r}"), "zipfile")
        if self.mode not in ("w", "x", "a"):
            raise ValueError("write() requires mode 'w', 'x', or 'a'")
        if self._shared is None:
            raise ValueError("Attempt to write ZIP archive that was already closed")
        _check_method(info.compress_type)
        RefuseLater(info.compress_type != ZIP_LZMA, "writing an archive with LZMA is not supported yet")
        is_small = info.file_size * 21 // 20 <= ZIP64_LIMIT and info.header_offset <= ZIP64_LIMIT
        RefuseLater(is_small and len(self.filelist) < ZIP_FILECOUNT_LIMIT, "writing an archive of more than 2 GB is not supported yet")

    def _writing(self, info: ZipInfo, is_large: bool) -> _ZipWriteFile:
        if self._is_writing:
            text = "Can't write to the ZIP file while there is another write handle open on it."
            raise ValueError(text + " Close the first handle before opening another.")
        info.compress_size = 0
        info.CRC = 0
        info.flag_bits = 0 if self._can_seek else _LATER_SIZES
        if not info.external_attr:
            info.external_attr = 0o600 << 16
        file = self._start_entry(info)
        file.write(info._header(is_large))
        self._is_writing = True
        return _ZipWriteFile(self, file, info, is_large)

    def _start_entry(self, info: ZipInfo) -> BufferedIOBase:
        shared = self._shared
        if shared is not None and self._can_seek:
            shared.file.seek(self.start_dir)
        info.header_offset = shared.file.tell() if shared is not None and self._can_seek else self.start_dir
        self._check_write(info)
        self._is_changed = True
        return self._check_use().file

    # A file of the archive is complete.
    def _end_writing(self, info: ZipInfo, is_large: bool) -> None:
        file = self._check_use().file
        self._is_writing = False
        self.start_dir = info.header_offset + len(info._header(is_large)) + info.compress_size
        if info.flag_bits & _LATER_SIZES:
            size = 8 if is_large else 4
            end = b"PK\7\x08" + _packed((info.CRC, 4), (info.compress_size, size), (info.file_size, size))
            file.write(end)
            self.start_dir += len(end)
        else:
            if not is_large:
                if info.file_size > ZIP64_LIMIT:
                    raise RuntimeError("File size too large, try using force_zip64")
                if info.compress_size > ZIP64_LIMIT:
                    raise RuntimeError("Compressed size too large, try using force_zip64")
            file.seek(info.header_offset)
            file.write(info._header(is_large))
            file.seek(self.start_dir)
        self.filelist.append(info)
        self.NameToInfo[info.filename] = info

    def _check_writer(self, end: str) -> None:
        if self._shared is None:
            raise ValueError("Attempt to write to ZIP archive that was already closed")
        if self._is_writing:
            raise ValueError("Can't write to ZIP archive while an open writing handle exists" + end)

    def write(
        self, filename: StrPath, arcname: str | None = None, compress_type: int | None = None,
        compresslevel: int | None = None,
    ) -> None:
        self._check_writer("")
        info = ZipInfo.from_file(filename, arcname, strict_timestamps=self._is_strict)
        if info.is_dir():
            self.mkdir(info)
            return
        info.compress_type = self.compression if compress_type is None else compress_type
        info.compress_level = self.compresslevel if compresslevel is None else compresslevel
        with _open_file(filename, "rb") as source, self._writing(info, False) as target:
            data = source.read(8192)
            while data:
                target.write(data)
                data = source.read(8192)

    def writestr(
        self, zinfo_or_arcname: str | ZipInfo, data: str | bytes | bytearray, compress_type: int | None = None,
        compresslevel: int | None = None,
    ) -> None:
        content = data.encode() if isinstance(data, str) else bytes(data)
        if isinstance(zinfo_or_arcname, ZipInfo):
            info = zinfo_or_arcname
        else:
            year, month, day, hour, minute, second = tuple(localtime())[:6]
            info = ZipInfo(zinfo_or_arcname, (year, month, day, hour, minute, second))
            info.compress_type = self.compression
            info.compress_level = self.compresslevel
            info.external_attr = 0o40775 << 16 | 0x10 if info.is_dir() else 0o600 << 16
        self._check_writer(".")
        if compress_type is not None:
            info.compress_type = compress_type
        if compresslevel is not None:
            info.compress_level = compresslevel
        info.file_size = len(content)
        with self._writing(info, False) as target:
            target.write(content)

    def mkdir(self, zinfo_or_directory_name: str | ZipInfo, mode: int = 511) -> None:
        if isinstance(zinfo_or_directory_name, ZipInfo):
            info = zinfo_or_directory_name
            if not info.is_dir():
                raise ValueError("The given ZipInfo does not describe a directory")
        else:
            name = zinfo_or_directory_name
            info = ZipInfo(name if name.endswith("/") else name + "/")
            info.external_attr = ((0o40000 | mode) & 0xFFFF) << 16 | 0x10
        self._check_writer("")
        file = self._start_entry(info)
        self.filelist.append(info)
        self.NameToInfo[info.filename] = info
        header = info._header(False)
        file.write(header)
        self.start_dir = info.header_offset + len(header)

    def close(self) -> None:
        shared = self._shared
        if shared is None:
            return
        if self._is_writing:
            text = "Can't close the ZIP file while there is an open writing handle on it."
            raise ValueError(text + " Close the writing handle before closing the zip.")
        try:
            if self.mode in ("w", "x", "a") and self._is_changed:
                self._write_end(shared.file)
        finally:
            self._shared = None
            shared.release()

    def _write_end(self, file: BufferedIOBase) -> None:
        if self._can_seek:
            file.seek(self.start_dir)
        size = 0
        for info in self.filelist:
            entry = info._entry()
            file.write(entry)
            size += len(entry)
        count = len(self.filelist)
        RefuseLater(self.start_dir <= ZIP64_LIMIT and size <= ZIP64_LIMIT, "writing an archive of more than 2 GB is not supported yet")
        numbers = _packed((0, 4), (count, 2), (count, 2), (size, 4), (self.start_dir, 4), (len(self._comment), 2))
        file.write(b"PK\5\6" + numbers + self._comment)
        if self.mode == "a":
            file.truncate()
        file.flush()

    # This runs when nobody needs the archive any more.
    def _give_up(self) -> None:
        if not self._is_ready:
            return
        try:
            self.close()
        except (OSError, ValueError):
            pass

def _looks_right(file: BufferedIOBase) -> bool:
    found = _find_end(file)
    if found is None:
        return False
    place, size, end, count, _ = found
    if (place, size, count) == (0, 0, 0):
        return True
    start = end - size
    if start < 0 or size < 46:
        return False
    file.seek(start)
    entry = file.read(46)
    return len(entry) == 46 and entry.startswith(b"PK\1\2")

def is_zipfile(filename: StrPath | BufferedIOBase) -> bool:
    try:
        if isinstance(filename, str):
            with _open_file(filename, "rb") as file:
                return _looks_right(file)
        before = filename.tell()
        is_one = _looks_right(filename)
        filename.seek(before)
        return is_one
    except (OSError, BadZipFile):
        return False

from zipfile._path import Path  # if named
