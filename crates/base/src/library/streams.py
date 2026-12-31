# Files with packed content: what `bz2`, `lzma` and `compression.zstd` have in common.
from io import BufferedIOBase, UnsupportedOperation
from io import _BufferedFile, _MadeFile, _opened
from typing import StrPath

class _Unpacker:
    def __init__(self) -> None:
        self.eof = False
        self.needs_input = True
        self.unused_data = b""

    def decompress(self, data: bytes | bytearray, max_length: int = -1) -> bytes:
        return b""

class _Packer:
    def compress(self, data: bytes | bytearray, /) -> bytes:
        return b""

    def flush(self) -> bytes:
        return b""

class _PackedFile(_MadeFile):
    def __init__(self, filename: StrPath | BufferedIOBase, kind: str, writer: _Packer | None) -> None:
        super().__init__()
        self._is_ready = False
        self._is_reading = writer is None
        self._is_own = isinstance(filename, str)
        self._file: BufferedIOBase = _opened(filename, kind) if isinstance(filename, str) else filename
        self._name = ""
        if isinstance(filename, str):
            self._name = filename
        elif isinstance(filename, _BufferedFile):
            self._name = filename.name
        self._reader = self._new_reader()
        self._writer = writer
        # From here on, the object can end by itself.
        self._is_ready = True

    # What unpacks the next part of the file.
    def _new_reader(self) -> _Unpacker:
        return _Unpacker()

    # The first data for a new reader. There is nothing if it doesn't belong to the file.
    def _begin(self, data: bytes) -> bytes | None:
        return self._reader.decompress(data, 131072)

    @property
    def mode(self) -> str:
        return "rb" if self._is_reading else "wb"

    @property
    def name(self) -> str:
        self._check()
        return self._name

    def _check_reads(self, what: str) -> None:
        self._check()
        if not self._is_reading:
            is_seek = what == "seek"
            raise UnsupportedOperation(
                "Seeking is only supported on files open for reading" if is_seek else "File not open for reading"
            )

    def _more(self) -> bytes:
        while True:
            is_new = self._reader.eof
            data = self._reader.unused_data if is_new else b""
            if not data and (is_new or self._reader.needs_input):
                data = self._file.read(131072)
                if not data:
                    if is_new:
                        return b""
                    raise EOFError("Compressed file ended before the end-of-stream marker was reached")
            part: bytes | None
            if is_new:
                self._reader = self._new_reader()
                part = self._begin(data)
                if part is None:
                    return b""
            else:
                part = self._reader.decompress(data, 131072)
            if part:
                return part

    def _restart(self) -> None:
        self._file.seek(0)
        self._reader = self._new_reader()

    def write(self, data: bytes | bytearray) -> int:
        self._check()
        if self._writer is None:
            raise UnsupportedOperation("File not open for writing")
        self._file.write(self._writer.compress(data))
        self._place += len(data)
        return len(data)

    def seekable(self) -> bool:
        self._check()
        return self._is_reading and self._file.seekable()

    def fileno(self) -> int:
        self._check()
        return self._file.fileno()

    def close(self) -> None:
        if self._is_closed:
            return
        try:
            if self._writer is not None:
                self._file.write(self._writer.flush())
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
