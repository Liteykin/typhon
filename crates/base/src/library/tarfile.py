# Later: PAX_NUMBER_FIELDS main TarFile.OPEN_METH TarFile.bz2open TarFile.chmod TarFile.extraction_filter TarFile.fileobject TarFile.gzopen TarFile.makedev TarFile.makedir TarFile.makefifo TarFile.makefile TarFile.makelink TarFile.makelink_with_filter TarFile.makeunknown TarFile.tarinfo TarFile.taropen TarFile.utime TarFile.xzopen TarFile.zstopen TarInfo.create_gnu_header TarInfo.create_pax_global_header TarInfo.create_pax_header TarInfo.create_ustar_header TarInfo.frombuf TarInfo.fromtarfile TarInfo.get_info TarInfo.sparse TarInfo.tarfile ExFileObject.detach ExFileObject.raw TarFile(copybufsize) TarFile(mtime) TarFile(tarinfo)
# Archives in the format of tar, also packed ones.
import grp
import os
import pwd
import zlib
from builtins.bytes import _bytes_decode, _bytes_find, _str_encode
from bz2 import BZ2Compressor, BZ2Decompressor, BZ2File
from gzip import BadGzipFile, GzipFile
from io import BufferedIOBase, _BufferedFile, _MadeFile, _opened, open as _open_file
from lzma import LZMADecompressor, LZMAError, LZMAFile
from stat import filemode
from time import localtime, time
from typing import Callable, Iterable, Iterator, StrPath

def RefuseLater(allowed: bool, text: str) -> None: ...

USTAR_FORMAT = 0
GNU_FORMAT = 1
PAX_FORMAT = 2
DEFAULT_FORMAT = PAX_FORMAT
ENCODING = "utf-8"

NUL = b"\0"
BLOCKSIZE = 512
RECORDSIZE = 10240
GNU_MAGIC = b"ustar  \0"
POSIX_MAGIC = b"ustar\x0000"
LENGTH_NAME = 100
LENGTH_LINK = 100
LENGTH_PREFIX = 155

REGTYPE = b"0"
AREGTYPE = b"\0"
LNKTYPE = b"1"
SYMTYPE = b"2"
CHRTYPE = b"3"
BLKTYPE = b"4"
DIRTYPE = b"5"
FIFOTYPE = b"6"
CONTTYPE = b"7"
GNUTYPE_LONGNAME = b"L"
GNUTYPE_LONGLINK = b"K"
GNUTYPE_SPARSE = b"S"
XHDTYPE = b"x"
XGLTYPE = b"g"
SOLARIS_XHDTYPE = b"X"
SUPPORTED_TYPES = (b"0", b"\0", b"1", b"2", b"5", b"6", b"7", b"3", b"4", b"L", b"K", b"S")
REGULAR_TYPES = (b"0", b"\0", b"7", b"S")
GNU_TYPES = (b"L", b"K", b"S")
PAX_FIELDS = ("path", "linkpath", "size", "mtime", "uid", "gid", "uname", "gname")
PAX_NAME_FIELDS = {"path", "linkpath", "uname", "gname"}

class TarError(Exception):
    __module__ = "tarfile"

class ExtractError(TarError):
    __module__ = "tarfile"

class ReadError(TarError):
    __module__ = "tarfile"

class CompressionError(TarError):
    __module__ = "tarfile"

class StreamError(TarError):
    __module__ = "tarfile"

class HeaderError(TarError):
    __module__ = "tarfile"

class EmptyHeaderError(HeaderError):
    __module__ = "tarfile"

class TruncatedHeaderError(HeaderError):
    __module__ = "tarfile"

class EOFHeaderError(HeaderError):
    __module__ = "tarfile"

class InvalidHeaderError(HeaderError):
    __module__ = "tarfile"

class SubsequentHeaderError(HeaderError):
    __module__ = "tarfile"

# A text with zeros after it, in a field of a header.
def stn(s: str | None, length: int, encoding: str, errors: str) -> bytes:
    if s is None:
        raise ValueError("metadata cannot contain None")
    data = _str_encode(s, encoding, errors)
    return data[:length] + bytes(max(length - len(data), 0))

def nts(s: bytes, encoding: str, errors: str) -> str:
    end = _bytes_find(s, b"\0")
    return _bytes_decode(s if end < 0 else s[:end], encoding, errors)

# A number in octal digits, or in bytes after one that says so.
def nti(s: bytes) -> int:
    if s[0] in (0o200, 0o377):
        return int.from_bytes(s[1:], "big") - (256 ** (len(s) - 1) if s[0] == 0o377 else 0)
    try:
        return int(nts(s, "ascii", "strict").strip() or "0", 8)
    except ValueError:
        raise InvalidHeaderError("invalid header") from None

def itn(n: int, digits: int = 8, format: int = DEFAULT_FORMAT) -> bytes | bytearray:
    if 0 <= n < 8 ** (digits - 1):
        return f"{n:0{digits - 1}o}".encode() + NUL
    limit = 256 ** (digits - 1)
    if format != GNU_FORMAT or not -limit <= n < limit:
        raise ValueError("overflow in number field")
    return bytearray((b"\x80" if n >= 0 else b"\xff") + (n % limit).to_bytes(digits - 1, "big"))

# The sum of the bytes of a header with spaces for the sum itself, without and with signs.
def calc_chksums(buf: bytes) -> tuple[int, int]:
    rest = buf[:148] + buf[156:512]
    total = 256 + sum(rest)
    return total, total - 256 * len([byte for byte in rest if byte > 127])

# Why a header can't be read, for the parts that read one after another.
class _NoHeader(HeaderError):
    __module__ = "tarfile"

    def __init__(self, text: str, kind: str) -> None:
        super().__init__(text)
        self.kind = kind

class FilterError(TarError):
    __module__ = "tarfile"

    def __init__(self, text: str, tarinfo: "TarInfo") -> None:
        super().__init__(text)
        self.tarinfo = tarinfo

class AbsolutePathError(FilterError):
    __module__ = "tarfile"

class OutsideDestinationError(FilterError):
    __module__ = "tarfile"

class SpecialFileError(FilterError):
    __module__ = "tarfile"

class AbsoluteLinkError(FilterError):
    __module__ = "tarfile"

class LinkOutsideDestinationError(FilterError):
    __module__ = "tarfile"

class LinkFallbackError(FilterError):
    __module__ = "tarfile"

def _padded(size: int) -> int:
    if size < 0:
        raise _NoHeader("invalid offset", "invalid")
    return -(-size // 512) * 512

# Texts and numbers of a header.
def _text(value: str, size: int, form: str, errors: str) -> bytes:
    return value.encode(form, errors)[:size].ljust(size, b"\0")

def _number(value: int, size: int, format: int) -> bytes:
    if 0 <= value < 8 ** (size - 1):
        return f"{value:0{size - 1}o}\0".encode()
    if format == GNU_FORMAT and -(256 ** (size - 1)) <= value < 256 ** (size - 1):
        return (b"\x80" if value >= 0 else b"\xff") + (value % 256 ** (size - 1)).to_bytes(size - 1, "big")
    raise ValueError("overflow in number field")

def _read_text(data: bytes, form: str) -> str:
    end = data.find(b"\0")
    raw = data if end < 0 else data[:end]
    text = ""
    is_right = True
    try:
        text = raw.decode(form)
    except UnicodeDecodeError:
        is_right = False
    RefuseLater(is_right, "a name in an archive that is no text in its encoding is not supported yet")
    return text

def _read_number(data: bytes) -> int:
    if data[0] == 0x80 or data[0] == 0xFF:
        value = int.from_bytes(data[1:], "big")
        return value if data[0] == 0x80 else value - 256 ** (len(data) - 1)
    end = data.find(b"\0")
    try:
        return int((data if end < 0 else data[:end]).decode("ascii").strip() or "0", 8)
    except ValueError:
        raise _NoHeader("invalid header", "invalid") from None

def _with_checksum(header: bytes) -> bytes:
    return header[:148] + f"{sum(header[:148]) + 256 + sum(header[156:]):06o}\0 ".encode() + header[156:]

def _records(headers: dict[str, str]) -> bytes:
    out = bytearray()
    for key, value in headers.items():
        rest = b" " + key.encode() + b"=" + value.encode() + b"\n"
        size = len(rest)
        # The size counts its own digits.
        while size != len(rest) + len(str(size)):
            size = len(rest) + len(str(size))
        out += str(size).encode() + rest
    return bytes(out)

def _special(name: str, type: bytes, data: bytes, magic: bytes) -> bytes:
    header = _text(name, 100, "ascii", "strict") + b"0000000\0" * 3 + _number(len(data), 12, USTAR_FORMAT)
    header += b"00000000000\0" + b" " * 8 + type + bytes(100) + magic + bytes(247)
    return _with_checksum(header) + data.ljust(_padded(len(data)), b"\0")

_NOT_KNOWN = "an attribute that a filter took away is not supported yet"
# A default that no caller gives.
_SAME = "\0same"
_SAME_NUMBER = -(1 << 61)

class TarInfo:
    __module__ = "tarfile"

    def __init__(self, name: str = "") -> None:
        self.name = name
        self.size = 0
        self.mtime: int | float = 0
        self.chksum = 0
        self.type = REGTYPE
        self.linkname = ""
        self.devmajor = 0
        self.devminor = 0
        self.offset = 0
        self.offset_data = 0
        self.pax_headers: dict[str, str] = {}
        self._mode = 0o644
        self._owner = (0, 0)
        self._names = ("", "")
        # Filters can take these away.
        self._has_mode = True
        self._has_owner = True
        self._target = ""

    @property
    def mode(self) -> int:
        RefuseLater(self._has_mode, _NOT_KNOWN)
        return self._mode

    @mode.setter
    def mode(self, mode: int) -> None:
        self._mode = mode
        self._has_mode = True

    @property
    def uid(self) -> int:
        RefuseLater(self._has_owner, _NOT_KNOWN)
        return self._owner[0]

    @uid.setter
    def uid(self, uid: int) -> None:
        self._owner = (uid, self._owner[1])

    @property
    def gid(self) -> int:
        RefuseLater(self._has_owner, _NOT_KNOWN)
        return self._owner[1]

    @gid.setter
    def gid(self, gid: int) -> None:
        self._owner = (self._owner[0], gid)

    @property
    def uname(self) -> str:
        RefuseLater(self._has_owner, _NOT_KNOWN)
        return self._names[0]

    @uname.setter
    def uname(self, uname: str) -> None:
        self._names = (uname, self._names[1])

    @property
    def gname(self) -> str:
        RefuseLater(self._has_owner, _NOT_KNOWN)
        return self._names[1]

    @gname.setter
    def gname(self, gname: str) -> None:
        self._names = (self._names[0], gname)

    @property
    def path(self) -> str:
        return self.name

    @path.setter
    def path(self, name: str) -> None:
        self.name = name

    @property
    def linkpath(self) -> str:
        return self.linkname

    @linkpath.setter
    def linkpath(self, linkname: str) -> None:
        self.linkname = linkname

    def __repr__(self) -> str:
        return f"<TarInfo {self.name!r} at {id(self):#x}>"

    def _copy(self) -> "TarInfo":
        made = TarInfo(self.name)
        made.size, made.mtime, made.chksum, made.type = self.size, self.mtime, self.chksum, self.type
        made.linkname, made.devmajor, made.devminor = self.linkname, self.devmajor, self.devminor
        made.offset, made.offset_data, made.pax_headers = self.offset, self.offset_data, self.pax_headers
        made._mode, made._owner, made._names = self._mode, self._owner, self._names
        made._has_mode, made._has_owner, made._target = self._has_mode, self._has_owner, self._target
        return made

    def replace(
        self, *, name: str = _SAME, mtime: int | float = _SAME_NUMBER, mode: int = _SAME_NUMBER,
        linkname: str = _SAME, uid: int = _SAME_NUMBER, gid: int = _SAME_NUMBER, uname: str = _SAME,
        gname: str = _SAME, deep: bool = True,
    ) -> "TarInfo":
        made = self._copy()
        if deep:
            made.pax_headers = dict(self.pax_headers)
        if name != _SAME:
            made.name = name
        if mtime != _SAME_NUMBER:
            made.mtime = mtime
        if mode != _SAME_NUMBER:
            made.mode = mode
        if linkname != _SAME:
            made.linkname = linkname
        made._owner = (
            made._owner[0] if uid == _SAME_NUMBER else uid, made._owner[1] if gid == _SAME_NUMBER else gid
        )
        made._names = (made._names[0] if uname == _SAME else uname, made._names[1] if gname == _SAME else gname)
        return made

    def isreg(self) -> bool:
        return self.type in (b"0", b"\0", b"7", b"S")

    def isfile(self) -> bool:
        return self.isreg()

    def isdir(self) -> bool:
        return self.type == DIRTYPE

    def issym(self) -> bool:
        return self.type == SYMTYPE

    def islnk(self) -> bool:
        return self.type == LNKTYPE

    def ischr(self) -> bool:
        return self.type == CHRTYPE

    def isblk(self) -> bool:
        return self.type == BLKTYPE

    def isfifo(self) -> bool:
        return self.type == FIFOTYPE

    def issparse(self) -> bool:
        return False

    def isdev(self) -> bool:
        return self.type in (CHRTYPE, BLKTYPE, FIFOTYPE)

    # Whether data comes after the header. That is so for types that nobody knows, too.
    def _has_data(self) -> bool:
        return self.isreg() or self.type not in (b"1", b"2", b"3", b"4", b"5", b"6", b"L", b"K")

    def tobuf(self, format: int = DEFAULT_FORMAT, encoding: str = ENCODING, errors: str = "surrogateescape") -> bytes:
        name = self.name + "/" if self.isdir() and not self.name.endswith("/") else self.name
        if format == USTAR_FORMAT:
            return self._ustar(name, encoding)
        if format == GNU_FORMAT:
            start = b""
            for text, kind in ((self.linkname, b"K"), (name, b"L")):
                raw = text.encode(encoding)
                if len(raw) > 100:
                    start += _special("././@LongLink", kind, raw + b"\0", b"ustar  \0")
            whole = (self.uid, self.gid, self.size, int(self.mtime))
            return start + self._header(name, "", whole, b"ustar  \0", encoding, "strict", GNU_FORMAT)
        if format == PAX_FORMAT:
            return self._pax(name)
        raise ValueError("invalid format")

    def _ustar(self, name: str, form: str) -> bytes:
        if len(self.linkname.encode(form)) > 100:
            raise ValueError("linkname is too long")
        prefix = ""
        if len(name.encode(form)) > 100:
            prefix, name = self._split(name, form)
        whole = (self.uid, self.gid, self.size, int(self.mtime))
        return self._header(name, prefix, whole, b"ustar\x0000", form, "strict", USTAR_FORMAT)

    def _split(self, name: str, form: str) -> tuple[str, str]:
        at = name.find("/")
        while at >= 0:
            if len(name[:at].encode(form)) <= 155 and len(name[at + 1:].encode(form)) <= 100:
                return name[:at], name[at + 1:]
            at = name.find("/", at + 1)
        raise ValueError("name is too long")

    def _pax(self, name: str) -> bytes:
        headers = dict(self.pax_headers)
        texts = (("path", name, 100), ("linkpath", self.linkname, 100), ("uname", self.uname, 32), ("gname", self.gname, 32))
        for key, value, most in texts:
            if key not in headers and (not value.isascii() or len(value) > most):
                headers[key] = value
        whole = [self.uid, self.gid, self.size, 0]
        for index, (key, limit) in enumerate((("uid", 7), ("gid", 7), ("size", 11))):
            if not 0 <= whole[index] < 8 ** limit:
                headers.setdefault(key, str(whole[index]))
                whole[index] = 0
        mtime = self.mtime
        if not 0 <= mtime < 8 ** 11:
            headers.setdefault("mtime", str(mtime))
        elif isinstance(mtime, float):
            headers.setdefault("mtime", str(mtime))
            whole[3] = round(mtime)
        else:
            whole[3] = mtime
        start = _special("././@PaxHeader", b"x", _records(headers), b"ustar\x0000") if headers else b""
        numbers = (whole[0], whole[1], whole[2], whole[3])
        return start + self._header(name, "", numbers, b"ustar\x0000", "ascii", "replace", USTAR_FORMAT)

    def _header(
        self, name: str, prefix: str, numbers: tuple[int, int, int, int], magic: bytes, form: str, errors: str,
        format: int,
    ) -> bytes:
        uid, gid, size, mtime = numbers
        device = bytes(16)
        if self.type in (CHRTYPE, BLKTYPE):
            device = _number(self.devmajor, 8, format) + _number(self.devminor, 8, format)
        return _with_checksum(
            _text(name, 100, form, errors) + _number(self.mode & 0o7777, 8, format) + _number(uid, 8, format)
            + _number(gid, 8, format) + _number(size, 12, format) + _number(mtime, 12, format) + b" " * 8 + self.type
            + _text(self.linkname, 100, form, errors) + magic + _text(self.uname, 32, form, errors)
            + _text(self.gname, 32, form, errors) + device + _text(prefix, 155, form, errors) + bytes(12)
        )

    # Takes over what a header in the newer format says about the entry after it.
    def _apply(self, headers: dict[str, str]) -> None:
        for key, value in headers.items():
            RefuseLater(not key.startswith("GNU.sparse."), "an archive with sparse files is not supported yet")
            if key == "path":
                self.name = value.rstrip("/")
            elif key == "linkpath":
                self.linkname = value
            elif key == "uname":
                self.uname = value
            elif key == "gname":
                self.gname = value
            elif key == "mtime":
                try:
                    self.mtime = float(value)
                except ValueError:
                    self.mtime = 0
            elif key in ("size", "uid", "gid"):
                number = 0
                try:
                    number = int(value)
                except ValueError:
                    pass
                if key == "size":
                    self.size = number
                elif key == "uid":
                    self.uid = number
                else:
                    self.gid = number
        self.pax_headers = dict(headers)

# In old archives, only a slash at the end of its name says that something is a folder. `is_first` is
# `False` if another header came before, which could have a better name.
def _entry_of(data: bytes, form: str, is_first: bool) -> TarInfo:
    if not data:
        raise _NoHeader("empty header", "empty")
    if len(data) != 512:
        raise _NoHeader("truncated header", "truncated")
    if not any(data):
        raise _NoHeader("end of file header", "end")
    found = _read_number(data[148:156])
    others = data[:148] + data[156:]
    signed = sum(others) + 256 - 256 * sum([byte > 127 for byte in others])
    if found not in (sum(others) + 256, signed):
        raise _NoHeader("bad checksum", "invalid")
    entry = TarInfo(_read_text(data[:100], form))
    entry._mode = _read_number(data[100:108])
    entry._owner = (_read_number(data[108:116]), _read_number(data[116:124]))
    entry.size = _read_number(data[124:136])
    entry.mtime = _read_number(data[136:148])
    entry.chksum = found
    entry.type = data[156:157]
    entry.linkname = _read_text(data[157:257], form)
    entry._names = (_read_text(data[265:297], form), _read_text(data[297:329], form))
    entry.devmajor = _read_number(data[329:337])
    entry.devminor = _read_number(data[337:345])
    prefix = _read_text(data[345:500], form)
    RefuseLater(entry.type != b"S", "an archive with sparse files is not supported yet")
    if is_first and entry.type == b"\0" and entry.name.endswith("/"):
        entry.type = DIRTYPE
    if entry.isdir():
        entry.name = entry.name.rstrip("/")
    if prefix and entry.type not in (b"L", b"K"):
        entry.name = prefix + "/" + entry.name
    return entry

# A file inside of an archive.
class ExFileObject(_MadeFile):
    __module__ = "tarfile"

    def __init__(self, file: BufferedIOBase, entry: TarInfo) -> None:
        super().__init__()
        self._file = file
        self.name = entry.name
        self.mode = "rb"
        self._start = entry.offset_data
        self._size = entry.size
        self._read_at = 0

    def __repr__(self) -> str:
        return f"<ExFileObject name={self.name!r}>"

    def __enter__(self) -> "ExFileObject":
        self._check()
        return self

    def _restart(self) -> None:
        self._read_at = 0

    def _more(self) -> bytes:
        size = min(65536, self._size - self._read_at)
        if size <= 0:
            return b""
        self._file.seek(self._start + self._read_at)
        data = self._file.read(size)
        if not data:
            raise ReadError("unexpected end of data")
        self._read_at += len(data)
        return data

    def seek(self, target: int, whence: int = 0) -> int:
        self._check_reads("seek")
        if whence == 1:
            target += self._place
        elif whence == 2:
            target += self._size
        elif whence != 0:
            raise ValueError(f"whence value {whence} unsupported")
        if target < 0:
            raise ValueError(f"negative seek value {target}")
        self._data = b""
        self._at = 0
        self._place = self._read_at = min(target, self._size)
        return self._place

    def seekable(self) -> bool:
        self._check()
        return self._file.seekable()

    def _check_reads(self, what: str) -> None:
        if self._is_closed:
            raise ValueError(f"{what.removesuffix('1')} of closed file")

    def readinto(self, buffer: bytearray, /) -> int:
        self._check_reads("readinto")
        return super().readinto(buffer)

    def readinto(self, buffer: memoryview, /) -> int:
        self._check_reads("readinto")
        return super().readinto(buffer)

    def readinto1(self, buffer: bytearray, /) -> int:
        self._check_reads("readinto")
        return super().readinto1(buffer)

    def readinto1(self, buffer: memoryview, /) -> int:
        self._check_reads("readinto")
        return super().readinto1(buffer)

    def close(self) -> None:
        self._is_closed = True

# An archive that is read or written from the start to the end, without going back.
class _Stream(BufferedIOBase):
    __module__ = "tarfile"

    def __init__(self, name: str, mode: str, kind: str, file: BufferedIOBase, is_own: bool, size: int, level: int) -> None:
        self.name = name
        self.mode = mode
        self._file = file
        self._is_own = is_own
        self._step = size
        self._kind = kind
        self._place = 0
        self._is_closed = False
        self._data = b""
        self._at = 0
        self._crc = 0
        self._written = 0
        self._deflater: zlib.Compress | None = None
        self._bz2: BZ2Compressor | None = None
        self._reader: BufferedIOBase | None = None
        if mode == "r":
            self._begin_reading()
        elif kind == "gz":
            self._deflater = zlib.compressobj(level, 8, -15)
            short = os.path.basename(name.removesuffix(".gz")).encode("latin-1", "replace")
            self._put(b"\x1f\x8b\x08\x08" + int(time()).to_bytes(4, "little") + b"\x02\xff" + short + b"\0")
        elif kind == "bz2":
            self._bz2 = BZ2Compressor(level)

    @property
    def closed(self) -> bool:
        return self._is_closed

    def _begin_reading(self) -> None:
        start = _Ahead(self._file, self._step)
        if self._kind == "*":
            first = start.first(10)
            RefuseLater(not first.startswith(b"\x28\xb5\x2f\xfd"), "the format of `zstd` is not supported yet")
            if first.startswith(b"\x1f\x8b\x08"):
                self._kind = "gz"
            elif first[:3] == b"BZh" and first[4:10] == b"1AY&SY":
                self._kind = "bz2"
            elif first.startswith((b"\x5d\0\0\x80", b"\xfd7zXZ")):
                self._kind = "xz"
            else:
                self._kind = "tar"
        if self._kind == "gz":
            if start.first(2) != b"\x1f\x8b":
                raise ReadError("not a gzip file")
            self._reader = GzipFile(fileobj=start, mode="rb")
        elif self._kind == "bz2":
            self._reader = BZ2File(start)
        elif self._kind == "xz":
            self._reader = LZMAFile(start)
        else:
            self._reader = start

    def _put(self, data: bytes) -> None:
        self._data += data
        while len(self._data) > self._step:
            self._file.write(self._data[:self._step])
            self._data = self._data[self._step:]

    def write(self, buffer: bytes | bytearray) -> int:
        data = bytes(buffer)
        self._place += len(data)
        if self._deflater is not None:
            self._crc = zlib.crc32(data, self._crc)
            self._written += len(data)
            data = self._deflater.compress(data)
        elif self._bz2 is not None:
            data = self._bz2.compress(data)
        self._put(data)
        return len(buffer)

    def read(self, size: int | None = -1) -> bytes:
        reader = self._reader
        if reader is None:
            return b""
        try:
            data = reader.read(size)
        except (EOFError, OSError, LZMAError, zlib.error):
            if self._kind == "tar":
                raise
            raise ReadError("invalid compressed data") from None
        self._place += len(data)
        return data

    def tell(self) -> int:
        return self._place

    def seek(self, target: int, whence: int = 0) -> int:
        if target < self._place:
            raise StreamError("seeking backwards is not allowed")
        while self._place < target:
            if not self.read(min(target - self._place, self._step)):
                break
        return self._place

    def readable(self) -> bool:
        return self.mode == "r"

    def writable(self) -> bool:
        return self.mode != "r"

    def close(self) -> None:
        if self._is_closed:
            return
        self._is_closed = True
        if self.mode != "r":
            if self._deflater is not None:
                end = self._crc.to_bytes(4, "little") + (self._written & 0xFFFFFFFF).to_bytes(4, "little")
                self._data += self._deflater.flush() + end
            elif self._bz2 is not None:
                self._data += self._bz2.flush()
            self._file.write(self._data)
        if self._is_own:
            self._file.close()

# Reads a file in pieces of one size. Its first bytes can be seen before they are read.
class _Ahead(_MadeFile):
    def __init__(self, file: BufferedIOBase, step: int) -> None:
        super().__init__()
        self._file = file
        self._step = step

    def _more(self) -> bytes:
        return self._file.read(self._step)

    def seekable(self) -> bool:
        return False

    def first(self, count: int) -> bytes:
        while len(self._data) < count:
            more = self._more()
            if not more:
                break
            self._data += more
        return self._data[:count]

def _is_inside(path: str, folder: str) -> bool:
    return path == folder or path.startswith(folder.rstrip("/") + "/")

# A path without links. A part that doesn't exist is no problem, but any other one is.
def _real(path: str) -> str:
    try:
        return os.path.realpath(path, strict=True)
    except FileNotFoundError:
        return os.path.realpath(path)

def _filtered(member: TarInfo, dest_path: str, is_data: bool) -> TarInfo:
    folder = _real(dest_path)
    made = member._copy()
    made.name = member.name.lstrip("/")
    if ".." in made.name.split("/"):
        made.name = os.path.normpath(made.name)
    target = _real(os.path.join(folder, made.name))
    # A link must not take the place of the folder itself.
    if not _is_inside(target, folder) or target == folder and (member.islnk() or member.issym()):
        text = f"{member.name!r} would be extracted to {target!r}, which is outside the destination"
        raise OutsideDestinationError(text, member)
    if member._has_mode:
        made._mode = member._mode & 0o755
        if is_data and (member.isreg() or member.islnk()):
            if not made._mode & 0o100:
                made._mode &= ~0o111
            made._mode |= 0o600
        elif is_data and (member.isdir() or member.issym()):
            made._has_mode = False
        elif is_data:
            raise SpecialFileError(f"{member.name!r} is a special file", member)
    if not is_data:
        return made
    made._has_owner = False
    if member.islnk() or member.issym():
        if member.linkname.startswith("/"):
            raise AbsoluteLinkError(f"{member.name!r} is a link to an absolute path", member)
        made.linkname = os.path.normpath(member.linkname)
        start = os.path.join(folder, os.path.dirname(made.name.rstrip("/"))) if member.issym() else folder
        target = _real(os.path.join(start, made.linkname))
        if not _is_inside(target, folder):
            text = f"{member.name!r} would link to {target!r}, which is outside the destination"
            raise LinkOutsideDestinationError(text, member)
    return made

def fully_trusted_filter(member: TarInfo, dest_path: str) -> TarInfo:
    return member

def tar_filter(member: TarInfo, dest_path: str) -> TarInfo:
    return _filtered(member, dest_path, False)

def data_filter(member: TarInfo, dest_path: str) -> TarInfo:
    return _filtered(member, dest_path, True)

def _named_filter(name: str | None) -> Callable[[TarInfo, str], TarInfo | None]:
    if name is None or name == "data":
        return data_filter
    if name == "tar":
        return tar_filter
    if name == "fully_trusted":
        return fully_trusted_filter
    raise ValueError(f"filter {name!r} not found")

class TarFile:
    __module__ = "tarfile"

    def __init__(
        self, name: StrPath | None = None, mode: str = "r", fileobj: BufferedIOBase | None = None,
        format: int | None = None, *, dereference: bool | None = None, ignore_zeros: bool | None = None,
        encoding: str | None = None, errors: str = "surrogateescape", pax_headers: dict[str, str] | None = None,
        debug: int | None = None, errorlevel: int | None = None, stream: bool = False,
    ) -> None:
        self.closed = True
        self._is_ready = False
        if mode not in ("r", "a", "w", "x"):
            raise ValueError("mode must be 'r', 'a', 'w' or 'x'")
        self.mode = mode
        self._is_own = fileobj is None
        if fileobj is None:
            RefuseLater(name is not None, "an archive without a name and a file is not supported yet")
            path = name or ""
            if mode == "a" and not os.path.exists(path):
                self.mode = mode = "w"
            fileobj = _open_file(path, "r+b") if mode == "a" else _opened(path, mode)
        elif name is None:
            name = _name_of(fileobj)
        self.name = os.path.abspath(name) if name else None
        self.fileobj: BufferedIOBase | None = fileobj
        self.format = DEFAULT_FORMAT if format is None else format
        self.dereference = bool(dereference)
        self.ignore_zeros = bool(ignore_zeros)
        self.encoding = encoding or ENCODING
        self.errors = errors
        self.pax_headers: dict[str, str] = {}
        if pax_headers is not None and self.format == PAX_FORMAT:
            self.pax_headers = pax_headers
        self.debug = debug or 0
        self.errorlevel = 1 if errorlevel is None else errorlevel
        self.stream = stream
        self.members: list[TarInfo] = []
        self._is_loaded = False
        self.offset = fileobj.tell()
        self.inodes: dict[tuple[int, int], str] = {}
        self._first: TarInfo | None = None
        self.closed = False
        is_done = False
        try:
            self._begin(fileobj)
            is_done = True
        finally:
            if not is_done:
                self.closed = True
                if self._is_own:
                    fileobj.close()
        # From here on, the object can end by itself.
        self._is_ready = True

    def _begin(self, file: BufferedIOBase) -> None:
        if self.mode == "r":
            self._first = self.next()
        elif self.mode == "a":
            # New files come after the last one.
            while True:
                file.seek(self.offset)
                try:
                    self.members.append(self._read_entry(file))
                except _NoHeader as error:
                    if error.kind == "end":
                        file.seek(self.offset)
                        break
                    raise ReadError(str(error)) from None
        else:
            self._is_loaded = True
            if self.pax_headers:
                data = _special("././@PaxHeader", b"g", _records(self.pax_headers), b"ustar\x0000")
                file.write(data)
                self.offset += len(data)

    @classmethod
    def open(
        cls, name: StrPath | None = None, mode: str = "r", fileobj: BufferedIOBase | None = None,
        bufsize: int = 10240, *, compresslevel: int | None = None, format: int | None = None,
        dereference: bool | None = None, ignore_zeros: bool | None = None, encoding: str | None = None,
        errors: str = "surrogateescape", pax_headers: dict[str, str] | None = None, debug: int | None = None,
        errorlevel: int | None = None, stream: bool = False, mtime: int | float | None = None,
    ) -> "TarFile":
        def made(name: StrPath | None, mode: str, file: BufferedIOBase | None, stream: bool) -> TarFile:
            return TarFile(
                name, mode, file, format, dereference=dereference, ignore_zeros=ignore_zeros, encoding=encoding,
                errors=errors, pax_headers=pax_headers, debug=debug, errorlevel=errorlevel, stream=stream,
            )

        def packed(kind: str) -> TarFile:
            return _open_packed(name, mode.split(":")[0] or "r", kind, fileobj, compresslevel, mtime, made, stream)

        if not name and fileobj is None:
            raise ValueError("nothing to open")
        if mode in ("r", "r:*"):
            RefuseLater(compresslevel is None and mtime is None, "these arguments for this mode are not supported yet")
            text = ""
            for kind in ("gz", "bz2", "xz", "zst", "tar"):
                before = fileobj.tell() if fileobj is not None else 0
                try:
                    if kind == "zst":
                        _check_zstd(name, fileobj)
                    return packed(kind)
                except (ReadError, CompressionError) as error:
                    problem = f"{type(error).__name__}({str(error)!r})"
                    text += f"\n- method {kind}: {problem}"
                    if fileobj is not None:
                        fileobj.seek(before)
            raise ReadError(f"file could not be opened successfully:{text}")
        if ":" in mode:
            before_kind, kind = mode.split(":", 1)
            if (kind or "tar") not in ("tar", "gz", "bz2", "xz", "zst"):
                raise CompressionError(f"unknown compression type {kind!r}")
            return packed(kind or "tar")
        if "|" in mode:
            start, kind = mode.split("|", 1)
            start = start or "r"
            if start not in ("r", "w"):
                raise ValueError("mode must be 'r' or 'w'")
            kind = kind or "tar"
            if kind not in ("*", "tar", "gz", "bz2", "xz", "zst") or kind == "*" and start == "w":
                raise CompressionError(f"unknown compression type {kind!r}")
            RefuseLater(kind != "zst" and (kind != "xz" or start == "r"), "writing this format is not supported yet")
            file = _opened(name or "", start) if fileobj is None else fileobj
            shown = name or (_name_of(file) if fileobj is not None else None) or ""
            level = 6 if compresslevel is None else compresslevel
            whole = _Stream(shown, start, kind, file, fileobj is None, bufsize, level)
            tar = made(name, start, whole, stream)
            tar._is_own = True
            return tar
        if mode in ("a", "w", "x"):
            RefuseLater(compresslevel is None and mtime is None, "these arguments for this mode are not supported yet")
            return made(name, mode, fileobj, stream)
        raise ValueError("undiscernible mode")

    def __enter__(self) -> "TarFile":
        self._check()
        return self

    def __exit__(self, type: type[BaseException] | None, value: BaseException | None, traceback: object) -> None:
        if type is None:
            self.close()
        else:
            if self._is_own and self.fileobj is not None:
                self.fileobj.close()
            self.closed = True

    def close(self) -> None:
        if self.closed:
            return
        self.closed = True
        file = self.fileobj
        if file is None:
            return
        try:
            if self.mode != "r":
                file.write(bytes(1024))
                self.offset += 1024
                rest = self.offset % 10240
                if rest:
                    file.write(bytes(10240 - rest))
        finally:
            if self._is_own:
                file.close()

    def _check(self, modes: str = "") -> BufferedIOBase:
        if self.closed or self.fileobj is None:
            raise OSError("TarFile is closed")
        if modes and self.mode not in modes:
            raise OSError(f"bad operation for mode {self.mode!r}")
        return self.fileobj

    def _read_entry(self, file: BufferedIOBase, is_first: bool = True) -> TarInfo:
        entry = _entry_of(file.read(512), self.encoding, is_first)
        entry.offset = file.tell() - 512
        if entry.type in (b"L", b"K"):
            data = file.read(_padded(entry.size))
            after = self._read_next(file)
            after.offset = entry.offset
            if entry.type == b"L":
                after.name = _read_text(data, self.encoding)
            else:
                after.linkname = _read_text(data, self.encoding)
            if after.isdir():
                after.name = after.name.removesuffix("/")
            return after
        if entry.type in (b"x", b"g", b"X"):
            return self._read_pax(file, entry)
        entry.offset_data = file.tell()
        self.offset = entry.offset_data + (_padded(entry.size) if entry._has_data() else 0)
        entry._apply(self.pax_headers)
        if entry.isdir():
            entry.name = entry.name.rstrip("/")
        return entry

    def _read_next(self, file: BufferedIOBase) -> TarInfo:
        try:
            return self._read_entry(file, False)
        except _NoHeader as error:
            raise _NoHeader(str(error), "subsequent") from None

    def _read_pax(self, file: BufferedIOBase, entry: TarInfo) -> TarInfo:
        data = file.read(_padded(entry.size))
        headers = self.pax_headers if entry.type == b"g" else dict(self.pax_headers)
        raw: list[tuple[bytes, bytes]] = []
        at = 0
        while at < len(data) and data[at]:
            digits = data[at:at + 21].split(b" ", 1)
            number = digits[0]
            is_right = len(digits) == 2 and 0 < len(number) <= 20 and all([48 <= digit < 58 for digit in number])
            size = int(number) if is_right else 0
            if size < 5 or at + size > len(data) or data[at + size - 1] != 10:
                raise _NoHeader("invalid header", "invalid")
            key, equals, value = data[at + len(number) + 1:at + size - 1].partition(b"=")
            if not key or not equals:
                raise _NoHeader("invalid header", "invalid")
            RefuseLater(key != b"hdrcharset", "an archive with names that are no text is not supported yet")
            raw.append((key, value))
            at += size
        for key, value in raw:
            headers[self._pax_value(key)] = self._pax_value(value)
        after = self._read_next(file)
        if entry.type != b"g":
            after._apply(headers)
            after.offset = entry.offset
            if "size" in headers:
                self.offset = after.offset_data + (_padded(after.size) if after._has_data() else 0)
        return after

    def _pax_value(self, value: bytes) -> str:
        text = ""
        is_right = True
        try:
            text = value.decode()
        except UnicodeDecodeError:
            is_right = False
        RefuseLater(is_right, "an archive with names that are no text is not supported yet")
        return text

    def next(self) -> TarInfo | None:
        file = self._check("ra")
        if self._first is not None:
            first = self._first
            self._first = None
            return first
        if self.offset != file.tell():
            if self.offset == 0:
                return None
            file.seek(self.offset - 1)
            if not file.read(1):
                raise ReadError("unexpected end of data")
        while True:
            try:
                entry = self._read_entry(file)
            except _NoHeader as error:
                if error.kind in ("end", "invalid") and self.ignore_zeros:
                    self.offset += 512
                    continue
                if error.kind == "subsequent":
                    raise ReadError(str(error)) from None
                if error.kind != "end" and self.offset == 0:
                    raise ReadError("empty file" if error.kind == "empty" else str(error)) from None
                self._is_loaded = True
                return None
            except zlib.error as error:
                raise ReadError(f"zlib error: {error}") from None
            if not self.stream:
                self.members.append(entry)
            return entry

    def getmembers(self) -> list[TarInfo]:
        self._check()
        while not self._is_loaded:
            self.next()
        return self.members

    def getnames(self) -> list[str]:
        return [entry.name for entry in self.getmembers()]

    def getmember(self, name: str) -> TarInfo:
        for entry in reversed(self.getmembers()):
            if entry.name == name.rstrip("/"):
                return entry
        raise KeyError(f"filename {name!r} not found")

    def __iter__(self) -> Iterator[TarInfo]:
        yield from self._each(None)

    def _each(self, members: Iterable[TarInfo] | None) -> Iterator[TarInfo]:
        if members is not None:
            yield from members
            return
        if self._is_loaded:
            yield from self.members
            return
        index = 0
        if self._first is not None:
            first = self.next()
            index += 1
            if first is not None:
                yield first
        while True:
            if index < len(self.members):
                entry: TarInfo | None = self.members[index]
            elif self._is_loaded:
                return
            else:
                entry = self.next()
            if entry is None:
                return
            index += 1
            yield entry

    def list(self, verbose: bool = True, *, members: Iterable[TarInfo] | None = None) -> None:
        self._check()
        for entry in self._each(members):
            text = ""
            if verbose:
                kinds = {b"2": 0o120000, b"3": 0o020000, b"4": 0o060000, b"5": 0o040000, b"6": 0o010000, b"1": 0}
                size = f"{entry.devmajor},{entry.devminor}" if entry.ischr() or entry.isblk() else str(entry.size)
                year, month, day, hour, minute, second = tuple(localtime(entry.mtime))[:6]
                text = filemode(entry.mode | kinds.get(entry.type, 0o100000))
                text += f" {entry.uname or entry.uid}/{entry.gname or entry.gid} {size:>10s} "
                text += f"{year}-{month:02d}-{day:02d} {hour:02d}:{minute:02d}:{second:02d} "
            text += entry.name + ("/ " if entry.isdir() else " ")
            if verbose and entry.issym():
                text += f"-> {entry.linkname} "
            elif verbose and entry.islnk():
                text += f"link to {entry.linkname} "
            print(text)

    def gettarinfo(
        self, name: StrPath | None = None, arcname: str | None = None, fileobj: BufferedIOBase | None = None
    ) -> TarInfo:
        self._check("awx")
        path = name or ""
        if fileobj is not None:
            path = _name_of(fileobj) or ""
        entry = TarInfo((path if arcname is None else arcname).lstrip("/"))
        if fileobj is not None:
            found = os.fstat(fileobj.fileno())
        else:
            found = os.stat(path) if self.dereference else os.lstat(path)
        kind = found.st_mode & 0o170000
        types = {0o100000: REGTYPE, 0o040000: DIRTYPE, 0o010000: FIFOTYPE, 0o120000: SYMTYPE}
        RefuseLater(kind in types, "a device or a socket in an archive is not supported yet")
        entry.type = types[kind]
        if kind == 0o100000:
            inode = (found.st_ino, found.st_dev)
            before = self.inodes.get(inode)
            if not self.dereference and found.st_nlink > 1 and before is not None and entry.name != before:
                entry.type = LNKTYPE
                entry.linkname = before
            else:
                self.inodes[inode] = entry.name
                entry.size = found.st_size
        elif kind == 0o120000:
            entry.linkname = os.readlink(path)
        entry.mode = found.st_mode
        entry._owner = (found.st_uid, found.st_gid)
        entry.mtime = found.st_mtime
        try:
            entry.uname = pwd.getpwuid(found.st_uid).pw_name
        except KeyError:
            pass
        try:
            entry.gname = grp.getgrgid(found.st_gid).gr_name
        except KeyError:
            pass
        return entry

    def add(
        self, name: StrPath, arcname: str | None = None, recursive: bool = True, *,
        filter: Callable[[TarInfo], TarInfo | None] | None = None,
    ) -> None:
        self._check("awx")
        inside = name if arcname is None else arcname
        if self.name is not None and os.path.abspath(name) == self.name:
            return
        entry: TarInfo | None = self.gettarinfo(name, inside)
        chosen = filter
        if chosen is not None and entry is not None:
            entry = chosen(entry)
        if entry is None:
            return
        if entry.isreg():
            with _open_file(name, "rb") as file:
                self.addfile(entry, file)
        else:
            self.addfile(entry)
            if entry.isdir() and recursive:
                for part in sorted(os.listdir(name)):
                    self.add(os.path.join(name, part), os.path.join(inside, part), recursive, filter=filter)

    def addfile(self, tarinfo: TarInfo, fileobj: BufferedIOBase | None = None) -> None:
        target = self._check("awx")
        if fileobj is None and tarinfo.isreg() and tarinfo.size != 0:
            raise ValueError("fileobj not provided for non zero-size regular file")
        entry = tarinfo._copy()
        header = entry.tobuf(self.format, self.encoding, self.errors)
        target.write(header)
        self.offset += len(header)
        if fileobj is not None:
            left = entry.size
            while left > 0:
                data = fileobj.read(min(left, 16384))
                if not data:
                    raise OSError("unexpected end of data")
                target.write(data)
                left -= len(data)
            target.write(bytes(_padded(entry.size) - entry.size))
            self.offset += _padded(entry.size)
        self.members.append(entry)

    def extractfile(self, member: str | TarInfo) -> ExFileObject | None:
        file = self._check("r")
        entry = member if isinstance(member, TarInfo) else self.getmember(member)
        if entry._has_data():
            return ExFileObject(file, entry)
        if entry.islnk() or entry.issym():
            if isinstance(file, _Stream):
                raise StreamError("cannot extract (sym)link as file object")
            return self.extractfile(self._target_of(entry))
        return None

    # The entry that a link leads to. Another name for a file can only mean one before it.
    def _target_of(self, entry: TarInfo) -> TarInfo:
        name = entry.linkname
        if entry.issym():
            name = "/".join([part for part in (os.path.dirname(entry.name), entry.linkname) if part])
        wanted = os.path.normpath(name)
        is_before = entry.issym()
        for other in reversed(self.getmembers()):
            if not is_before:
                is_before = other.offset == entry.offset
            elif os.path.normpath(other.name) == wanted:
                return other
        raise KeyError(f"linkname {name!r} not found")

    def extract(
        self, member: str | TarInfo, path: StrPath = "", set_attrs: bool = True, *, numeric_owner: bool = False,
        filter: str | None = None,
    ) -> None:
        self._extract(member, path, set_attrs, numeric_owner, _named_filter(filter))

    def extract(
        self, member: str | TarInfo, path: StrPath = "", set_attrs: bool = True, *, numeric_owner: bool = False,
        filter: Callable[[TarInfo, str], TarInfo | None],
    ) -> None:
        self._extract(member, path, set_attrs, numeric_owner, filter)

    def _extract(
        self, member: str | TarInfo, path: str, sets: bool, numeric_owner: bool,
        filter: Callable[[TarInfo, str], TarInfo | None],
    ) -> None:
        self._check("r")
        entry = self._for_extraction(member if isinstance(member, TarInfo) else self.getmember(member), filter, path)
        if entry is not None:
            self._extract_one(entry, path, sets, numeric_owner, filter)

    def extractall(
        self, path: StrPath = ".", members: Iterable[TarInfo] | None = None, *, numeric_owner: bool = False,
        filter: str | None = None,
    ) -> None:
        self._extract_all(path, members, numeric_owner, _named_filter(filter))

    def extractall(
        self, path: StrPath = ".", members: Iterable[TarInfo] | None = None, *, numeric_owner: bool = False,
        filter: Callable[[TarInfo, str], TarInfo | None],
    ) -> None:
        self._extract_all(path, members, numeric_owner, filter)

    def _extract_all(
        self, path: str, members: Iterable[TarInfo] | None, numeric_owner: bool,
        filter: Callable[[TarInfo, str], TarInfo | None],
    ) -> None:
        self._check("r")
        chosen = filter
        folders: list[TarInfo] = []
        for member in self._each(members):
            entry = self._for_extraction(member, filter, path)
            if entry is None:
                continue
            if entry.isdir():
                # They get their attributes when nothing changes them any more.
                folders.append(member)
            self._extract_one(entry, path, not entry.isdir(), numeric_owner, filter)
        for member in sorted(folders, key=lambda folder: folder.name, reverse=True):
            try:
                again = chosen(member, path)
            except (OSError, FilterError):
                continue
            if again is None:
                continue
            target = os.path.join(path, again.name)
            try:
                if os.lstat(target).st_mode & 0o170000 != 0o040000:
                    continue
            except FileNotFoundError:
                continue
            try:
                self._set_attributes(again, target, numeric_owner)
            except ExtractError:
                if self.errorlevel > 1:
                    raise

    def _for_extraction(
        self, member: TarInfo, filter: Callable[[TarInfo, str], TarInfo | None], path: str
    ) -> TarInfo | None:
        entry: TarInfo | None = None
        chosen = filter
        try:
            entry = chosen(member, path)
        except (OSError, FilterError):
            if self.errorlevel > 0:
                raise
        if entry is not None and entry.islnk():
            entry = entry._copy()
            entry._target = os.path.join(path, entry.linkname)
        return entry

    def _extract_one(
        self, entry: TarInfo, path: str, sets: bool, numeric_owner: bool,
        filter: Callable[[TarInfo, str], TarInfo | None],
    ) -> None:
        try:
            self._extract_to(entry, os.path.join(path, entry.name), sets, numeric_owner, filter, path)
        except (OSError, FilterError):
            if self.errorlevel > 0:
                raise
        except ExtractError:
            if self.errorlevel > 1:
                raise

    def _extract_to(
        self, entry: TarInfo, target: str, sets: bool, numeric_owner: bool,
        filter: Callable[[TarInfo, str], TarInfo | None], root: str,
    ) -> None:
        target = target.rstrip("/")
        above = os.path.dirname(target)
        if above and not os.path.exists(above):
            os.makedirs(above, exist_ok=True)
        if entry.isdir():
            try:
                if entry._has_mode:
                    os.mkdir(target, 0o700)
                else:
                    os.mkdir(target)
            except FileExistsError:
                if not os.path.isdir(target):
                    raise
        elif entry.isfifo():
            os.mkfifo(target)
        elif entry.islnk() or entry.issym():
            try:
                is_made = self._made_link(entry, target)
            except OSError:
                try:
                    self._target_of(entry)
                except KeyError:
                    raise ExtractError("unable to resolve link inside archive") from None
                is_made = False
            if not is_made:
                self._extract_target(entry, target, sets, numeric_owner, filter, root)
                return
        else:
            RefuseLater(not entry.isdev(), "taking a device out of an archive is not supported yet")
            self._write_file(entry, target)
        if sets:
            self._set_attributes(entry, target, numeric_owner)

    def _write_file(self, entry: TarInfo, target: str) -> None:
        source = self._check()
        source.seek(entry.offset_data)
        with _open_file(target, "wb") as file:
            left = entry.size
            while left > 0:
                data = source.read(min(left, 65536))
                if not data:
                    raise ReadError("unexpected end of data")
                file.write(data)
                left -= len(data)

    # Makes the link, unless it is another name for a file that isn't there.
    def _made_link(self, entry: TarInfo, target: str) -> bool:
        if entry.islnk() and not os.path.exists(entry._target):
            return False
        if os.path.lexists(target):
            os.unlink(target)
        if entry.issym():
            os.symlink(entry.linkname, target)
        else:
            os.link(entry._target, target)
        return True

    # Takes out the file that a link leads to in the place of the link.
    def _extract_target(
        self, entry: TarInfo, target: str, sets: bool, numeric_owner: bool,
        filter: Callable[[TarInfo, str], TarInfo | None], root: str,
    ) -> None:
        found = self._target_of(entry)
        other: TarInfo | None = found.replace(name=entry.name, deep=False)
        chosen = filter
        try:
            if other is not None:
                other = chosen(other, root)
        except (OSError, FilterError) as error:
            text = f"link {entry.name!r} would be extracted as a copy of {found.name!r}, which was rejected"
            raise LinkFallbackError(text, entry) from error
        if other is not None:
            self._extract_to(other, target, sets, numeric_owner, filter, root)

    def _set_attributes(self, entry: TarInfo, target: str, numeric_owner: bool) -> None:
        self.chown(entry, target, numeric_owner)
        if entry.issym():
            return
        if entry._has_mode:
            try:
                os.chmod(target, entry.mode)
            except OSError:
                raise ExtractError("could not change mode") from None
        try:
            os.utime(target, (entry.mtime, entry.mtime))
        except OSError:
            raise ExtractError("could not change modification time") from None

    # Only the administrator can give a file to somebody else.
    def chown(self, tarinfo: TarInfo, targetpath: str, numeric_owner: bool) -> None:
        if os.geteuid() != 0 or not tarinfo._has_owner:
            return
        uid, gid = tarinfo._owner
        if not numeric_owner:
            try:
                if tarinfo.gname:
                    gid = grp.getgrnam(tarinfo.gname).gr_gid
            except KeyError:
                pass
            try:
                if tarinfo.uname:
                    uid = pwd.getpwnam(tarinfo.uname).pw_uid
            except KeyError:
                pass
        try:
            os.lchown(targetpath, uid, gid)
        except OSError:
            raise ExtractError("could not change owner") from None

    # This runs when nobody needs the archive any more.
    def _give_up(self) -> None:
        if self._is_ready and self._is_own and self.fileobj is not None:
            self.fileobj.close()

def _name_of(file: BufferedIOBase) -> str | None:
    if isinstance(file, _BufferedFile):
        return file.name
    if isinstance(file, GzipFile):
        return file.name
    return None

def _check_zstd(name: StrPath | None, file: BufferedIOBase | None) -> None:
    first = b""
    if file is not None:
        first = file.read(4)
    elif name is not None:
        with _open_file(name, "rb") as own:
            first = own.read(4)
    RefuseLater(first != b"\x28\xb5\x2f\xfd", "the format of `zstd` is not supported yet")
    raise ReadError("not a zstd file")

def _open_packed(
    name: StrPath | None, mode: str, kind: str, file: BufferedIOBase | None, level: int | None,
    mtime: int | float | None, made: Callable[[StrPath | None, str, BufferedIOBase | None, bool], TarFile],
    stream: bool,
) -> TarFile:
    if kind == "tar":
        return made(name, mode, file, stream)
    if mode not in ("r", "w", "x"):
        raise ValueError("mode must be 'r', 'w' or 'x'")
    RefuseLater(kind != "zst" and (kind != "xz" or mode == "r"), "writing this format is not supported yet")
    text = {"gz": "not a gzip file", "bz2": "not a bzip2 file"}.get(kind, "not an lzma file")
    packed: BufferedIOBase | None = None
    is_done = False
    try:
        if kind == "gz":
            packed = GzipFile(name, mode + "b", 6 if level is None else level, file, mtime)
        elif kind == "bz2":
            whole = file if file is not None else _opened(name or "", mode)
            packed = BZ2File(whole, mode, compresslevel=9 if level is None else level)
        else:
            packed = LZMAFile(file if file is not None else _opened(name or "", mode))
        tar = made(name, mode, packed, stream)
        tar._is_own = True
        is_done = True
        return tar
    except (EOFError, LZMAError):
        raise ReadError(text) from None
    except OSError:
        if mode != "r" or packed is None:
            raise
        raise ReadError(text) from None
    finally:
        if not is_done and packed is not None:
            packed.close()

def open(
    name: StrPath | None = None, mode: str = "r", fileobj: BufferedIOBase | None = None, bufsize: int = 10240, *,
    compresslevel: int | None = None, format: int | None = None, dereference: bool | None = None,
    ignore_zeros: bool | None = None, encoding: str | None = None, errors: str = "surrogateescape",
    pax_headers: dict[str, str] | None = None, debug: int | None = None, errorlevel: int | None = None,
    stream: bool = False, mtime: int | float | None = None,
) -> TarFile:
    return TarFile.open(
        name, mode, fileobj, bufsize, compresslevel=compresslevel, format=format, dereference=dereference,
        ignore_zeros=ignore_zeros, encoding=encoding, errors=errors, pax_headers=pax_headers, debug=debug,
        errorlevel=errorlevel, stream=stream, mtime=mtime,
    )

def is_tarfile(name: StrPath | BufferedIOBase) -> bool:
    try:
        if isinstance(name, str):
            open(name).close()
        else:
            before = name.tell()
            open(fileobj=name).close()
            name.seek(before)
        return True
    except TarError:
        return False
