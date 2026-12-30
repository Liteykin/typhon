# Later: KSDATAFORMAT_SUBTYPE_PCM Wave_read.initfp Wave_write.initfp
# Sound files with plain samples.
from io import BufferedIOBase, _opened
from struct import error
from typing import Literal, NamedTuple, StrPath

WAVE_FORMAT_PCM = 1
WAVE_FORMAT_IEEE_FLOAT = 3
WAVE_FORMAT_EXTENSIBLE = 0xFFFE

# The bytes that stand for plain samples in the longer form of the format.
_PLAIN = b"\x01\x00\x00\x00\x00\x00\x10\x00\x80\x00\x00\xaa\x008\x9bq"

class Error(Exception): pass

# The number at a place in `data`.
def _short(data: bytes, at: int) -> int:
    return int.from_bytes(data[at:at + 2], "little")

def _long(data: bytes, at: int) -> int:
    return int.from_bytes(data[at:at + 4], "little")

def _as_short(value: int) -> bytes:
    if not 0 <= value < 1 << 16:
        raise error("'H' format requires 0 <= number <= 65535")
    return value.to_bytes(2, "little")

def _as_long(value: int) -> bytes:
    if not 0 <= value < 1 << 32:
        raise error("'L' format requires 0 <= number <= 4294967295")
    return value.to_bytes(4, "little")

class _wave_params(NamedTuple):
    nchannels: int
    sampwidth: int
    framerate: int
    nframes: int
    comptype: str
    compname: str

class Wave_read:
    def __init__(self, f: StrPath | BufferedIOBase) -> None:
        self._is_own = isinstance(f, str)
        self._file: BufferedIOBase | None = _opened(f, "r") if isinstance(f, str) else f
        self._nchannels = 0
        self._sampwidth = 0
        self._framerate = 0
        self._nframes = 0
        self._format = 0
        self._framesize = 0
        self._at = 0
        # How much is left of the whole and of the samples.
        self._left = 8
        self._size = 0
        self._samples_left = 0
        # Where the samples start, or -1 if the file can't go back.
        self._start = -1
        self._must_seek = False
        try:
            self._read_header()
        except BaseException:
            self.close()
            raise

    def __enter__(self) -> "Wave_read":
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    def _take(self, size: int) -> bytes:
        if self._file is None:
            return b""
        data = self._file.read(min(size, self._left))
        self._left -= len(data)
        return data

    # Goes on after `size` bytes. A part that claims to be longer than the whole can't be skipped.
    def _skip(self, size: int) -> None:
        if size > self._left and self._file is not None and self._file.seekable():
            raise RuntimeError
        self._take(size)

    # The name and the size of the next part.
    def _next_part(self) -> tuple[bytes, int]:
        head = self._take(8)
        if len(head) < 8:
            raise EOFError
        return head[:4], int.from_bytes(head[4:], "little")

    def _read_header(self) -> None:
        name, size = self._next_part()
        if name != b"RIFF":
            raise Error("file does not start with RIFF id")
        self._left = size
        if self._take(4) != b"WAVE":
            raise Error("not a WAVE file")
        has_format = False
        while True:
            try:
                name, size = self._next_part()
            except EOFError:
                raise Error("fmt chunk and/or data chunk missing")
            if name == b"data":
                if not has_format:
                    raise Error("data chunk before fmt chunk")
                self._size = self._samples_left = size
                self._nframes = size // self._framesize
                if self._file is not None and self._file.seekable():
                    self._start = self._file.tell()
                return
            used = 0
            if name == b"fmt ":
                data = self._take(min(size, 16))
                if len(data) == 16 and _short(data, 0) == WAVE_FORMAT_EXTENSIBLE:
                    data += self._take(min(size - 16, 24))
                self._read_format(data)
                has_format = True
                used = len(data)
            self._skip(size + size % 2 - used)

    def _read_format(self, data: bytes) -> None:
        if len(data) < 14:
            raise EOFError
        self._format, self._nchannels, self._framerate = _short(data, 0), _short(data, 2), _long(data, 4)
        if self._format not in (WAVE_FORMAT_PCM, WAVE_FORMAT_IEEE_FLOAT, WAVE_FORMAT_EXTENSIBLE):
            raise Error(f"unknown format: {self._format!r}")
        if len(data) < 16:
            raise EOFError
        self._sampwidth = (_short(data, 14) + 7) // 8
        if self._format == WAVE_FORMAT_EXTENSIBLE:
            kind = data[24:40]
            if len(data) < 24 or len(kind) < 16:
                raise EOFError
            if kind != _PLAIN:
                raise Error(f"unknown extended format: {_as_uuid(kind)}")
        if not self._sampwidth:
            raise Error("bad sample width")
        if not self._nchannels:
            raise Error("bad # of channels")
        self._framesize = self._nchannels * self._sampwidth

    def getfp(self) -> BufferedIOBase | None:
        return self._file

    def rewind(self) -> None:
        self._must_seek = True
        self._at = 0

    def close(self) -> None:
        if self._is_own and self._file is not None:
            self._file.close()
        self._file = None

    def tell(self) -> int:
        return self._at

    def getnchannels(self) -> int:
        return self._nchannels

    def getnframes(self) -> int:
        return self._nframes

    def getsampwidth(self) -> int:
        return self._sampwidth

    def getframerate(self) -> int:
        return self._framerate

    def getformat(self) -> int:
        return self._format

    def getcomptype(self) -> str:
        return "NONE"

    def getcompname(self) -> str:
        return "not compressed"

    def getparams(self) -> _wave_params:
        return _wave_params(
            self._nchannels, self._sampwidth, self._framerate, self._nframes, "NONE", "not compressed"
        )

    def setpos(self, pos: int) -> None:
        if pos < 0 or pos > self._nframes:
            raise Error("position not in range")
        self._at = pos
        self._must_seek = True

    def readframes(self, nframes: int) -> bytes:
        file = self._file
        if self._must_seek and file is not None:
            if self._start < 0:
                raise OSError("cannot seek")
            done = self._size - self._samples_left
            at = self._at * self._framesize
            if at - done > self._left:
                raise RuntimeError
            file.seek(self._start + at)
            self._samples_left = self._size - at
            self._left += done - at
            self._must_seek = False
        if nframes == 0 or file is None:
            return b""
        size = self._samples_left if nframes < 0 else min(nframes * self._framesize, self._samples_left)
        data = self._take(size)
        self._samples_left -= len(data)
        self._at += len(data) // self._framesize
        return data

def _as_uuid(data: bytes) -> str:
    return f"{_long(data, 0):08x}-{_short(data, 4):04x}-{_short(data, 6):04x}-{data[8:10].hex()}-{data[10:].hex()}"

class Wave_write:
    def __init__(self, f: StrPath | BufferedIOBase) -> None:
        self._is_ready = False
        self._is_own = isinstance(f, str)
        self._file: BufferedIOBase | None = _opened(f, "w") if isinstance(f, str) else f
        self._nchannels = 0
        self._sampwidth = 0
        self._framerate = 0
        self._nframes = 0
        self._format = WAVE_FORMAT_PCM
        self._comptype: str | None = None
        self._compname = ""
        self._frames_written = 0
        # The size of the samples in the header, and what is written of them.
        self._told = 0
        self._written = 0
        self._has_header = False
        # Where the header starts, or -1 if the file can't go back.
        self._start = -1
        # From here on, the object can end by itself.
        self._is_ready = True

    def __enter__(self) -> "Wave_write":
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    # This runs when nobody needs the file any more.
    def _give_up(self) -> None:
        if not self._is_ready:
            return
        try:
            self.close()
        except (OSError, ValueError, Error, error):
            pass

    def _check_start(self) -> None:
        if self._written:
            raise Error("cannot change parameters after starting to write")

    def setnchannels(self, nchannels: int) -> None:
        self._check_start()
        if nchannels < 1:
            raise Error("bad # of channels")
        self._nchannels = nchannels

    def getnchannels(self) -> int:
        if not self._nchannels:
            raise Error("number of channels not set")
        return self._nchannels

    def setsampwidth(self, sampwidth: int) -> None:
        self._check_start()
        _check_width(sampwidth, self._format)
        self._sampwidth = sampwidth

    def getsampwidth(self) -> int:
        if not self._sampwidth:
            raise Error("sample width not set")
        return self._sampwidth

    def setframerate(self, framerate: float) -> None:
        self._check_start()
        if framerate <= 0 or round(framerate) == 0:
            raise Error("bad frame rate")
        self._framerate = int(round(framerate))

    def getframerate(self) -> int:
        if not self._framerate:
            raise Error("frame rate not set")
        return self._framerate

    def setnframes(self, nframes: int) -> None:
        self._check_start()
        self._nframes = nframes

    def getnframes(self) -> int:
        return self._frames_written

    def setformat(self, format: int) -> None:
        self._check_start()
        if format not in (WAVE_FORMAT_PCM, WAVE_FORMAT_IEEE_FLOAT):
            raise Error("unsupported wave format")
        if self._sampwidth:
            _check_width(self._sampwidth, format)
        self._format = format

    def getformat(self) -> int:
        return self._format

    def setcomptype(self, comptype: str, compname: str) -> None:
        self._check_start()
        if comptype != "NONE":
            raise Error("unsupported compression type")
        self._comptype = comptype
        self._compname = compname

    def getcomptype(self) -> str:
        if self._comptype is None:
            raise AttributeError("'Wave_write' object has no attribute '_comptype'")
        return self._comptype

    def getcompname(self) -> str:
        if self._comptype is None:
            raise AttributeError("'Wave_write' object has no attribute '_compname'")
        return self._compname

    def setparams(self, params: _wave_params) -> None:
        self._set_all(params[0], params[1], params[2], params[3], params[4], params[5], WAVE_FORMAT_PCM)

    def setparams(self, params: tuple[int, int, float, int, str, str]) -> None:
        self._set_all(params[0], params[1], params[2], params[3], params[4], params[5], WAVE_FORMAT_PCM)

    def setparams(self, params: tuple[int, int, float, int, str, str, int]) -> None:
        self._set_all(params[0], params[1], params[2], params[3], params[4], params[5], params[6])

    def _set_all(
        self, nchannels: int, sampwidth: int, framerate: float, nframes: int, comptype: str, compname: str, format: int
    ) -> None:
        self._check_start()
        self.setnchannels(nchannels)
        self.setformat(format)
        self.setsampwidth(sampwidth)
        self.setframerate(framerate)
        self.setnframes(nframes)
        self.setcomptype(comptype, compname)

    def getparams(self) -> _wave_params:
        if not self._nchannels or not self._sampwidth or not self._framerate:
            raise Error("not all parameters set")
        return _wave_params(
            self._nchannels, self._sampwidth, self._framerate, self._nframes, self.getcomptype(), self._compname
        )

    def tell(self) -> int:
        return self._frames_written

    def writeframesraw(self, data: bytes) -> None:
        self._write_header(len(data))
        self._frames_written += len(data) // (self._sampwidth * self._nchannels)
        if self._file is None:
            raise AttributeError("'NoneType' object has no attribute 'write'")
        self._file.write(data)
        self._written += len(data)

    def writeframes(self, data: bytes) -> None:
        self.writeframesraw(data)
        if self._told != self._written:
            self._correct_header()

    def close(self) -> None:
        file = self._file
        if file is None:
            return
        try:
            self._write_header(0)
            if self._told != self._written:
                self._correct_header()
            if self._written % 2:
                file.write(b"\x00")
            file.flush()
        finally:
            self._file = None
            if self._is_own:
                file.close()

    # How long everything is that comes after the first eight bytes.
    def _whole_size(self) -> int:
        return (48 if self._format == WAVE_FORMAT_IEEE_FLOAT else 36) + self._told + self._told % 2

    def _write_header(self, size: int) -> None:
        if self._has_header:
            return
        if not self._nchannels:
            raise Error("# channels not specified")
        if not self._sampwidth:
            raise Error("sample width not specified")
        if not self._framerate:
            raise Error("sampling rate not specified")
        file = self._file
        if file is None:
            return
        frame = self._nchannels * self._sampwidth
        if not self._nframes:
            self._nframes = size // frame
        self._told = self._nframes * frame
        if file.seekable():
            self._start = file.tell()
        head = b"RIFF" + _as_long(self._whole_size()) + b"WAVEfmt " + _as_long(16)
        head += _as_short(self._format) + _as_short(self._nchannels) + _as_long(self._framerate)
        head += _as_long(self._framerate * frame) + _as_short(frame) + _as_short(self._sampwidth * 8)
        if self._format == WAVE_FORMAT_IEEE_FLOAT:
            head += b"fact" + _as_long(4) + _as_long(self._nframes)
        file.write(head + b"data" + _as_long(self._told))
        self._has_header = True

    def _correct_header(self) -> None:
        file = self._file
        if file is None:
            return
        if self._start < 0:
            raise OSError("cannot seek")
        end = file.tell()
        self._told = self._written
        is_float = self._format == WAVE_FORMAT_IEEE_FLOAT
        file.seek(self._start + 4)
        file.write(_as_long(self._whole_size()))
        if is_float:
            file.seek(self._start + 44)
            file.write(_as_long(self._written // (self._nchannels * self._sampwidth)))
        file.seek(self._start + (52 if is_float else 40))
        file.write(_as_long(self._written))
        file.seek(end)

def _check_width(width: int, format: int) -> None:
    if format == WAVE_FORMAT_IEEE_FLOAT:
        if width not in (4, 8):
            raise Error("unsupported sample width for IEEE float format")
    elif width < 1 or width > 4:
        raise Error("bad sample width")

def open(f: StrPath | BufferedIOBase, mode: Literal["w", "wb"]) -> Wave_write:
    return Wave_write(f)

def open(f: StrPath | BufferedIOBase, mode: Literal["r", "rb"] | None = None) -> Wave_read:
    return Wave_read(f)
