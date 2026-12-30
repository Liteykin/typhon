# The lines of several files, one after the other.
import os
import sys
from contextlib import _end_output, _send_output
from io import TextIOBase, TextIOWrapper, open
from gzip import open as _open_gzip
from bz2 import open as _open_bz2
from typing import Callable, StrPath

def RefuseLater(allowed: bool, text: str) -> None: ...

type _Hook = Callable[[str, str], TextIOBase]

class FileInput:
    def __init__(
        self, files: StrPath | list[str] | tuple[str, ...] | None = None, inplace: bool = False, backup: str = "", *,
        mode: str = "r", openhook: _Hook | None = None, encoding: str | None = None, errors: str | None = None,
    ) -> None:
        if files is None:
            self._files = sys.argv[1:] or ["-"]
        elif isinstance(files, str):
            self._files = [files]
        else:
            self._files = [name for name in files]
        if mode not in ("r", "rb"):
            raise ValueError("FileInput opening mode must be 'r' or 'rb'")
        if inplace and openhook is not None:
            raise ValueError("FileInput cannot use an opening hook in inplace mode")
        RefuseLater(mode == "r", "`fileinput` for bytes is not supported yet")
        RefuseLater(openhook is None or encoding is None, "an encoding for an opening hook is not supported yet")
        self._openhook = openhook
        self._inplace = inplace
        self._backup = backup
        self._encoding = encoding
        self._errors = errors
        self._filename: str | None = None
        self._before = 0
        self._count = 0
        self._is_stdin = False
        self._file: TextIOBase | None = None
        # The new file, while the program's output goes into it.
        self._output: TextIOWrapper | None = None
        self._old = ""

    def __enter__(self) -> "FileInput":
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    def __iter__(self) -> "FileInput":
        return self

    def __next__(self) -> str:
        line = self.readline()
        if not line:
            raise StopIteration
        return line

    def close(self) -> None:
        try:
            self.nextfile()
        finally:
            self._files = []

    def nextfile(self) -> None:
        output, file, old = self._output, self._file, self._old
        self._output = self._file = None
        self._old = ""
        try:
            if output is not None:
                _end_output()
                output.close()
        finally:
            try:
                if file is not None and not self._is_stdin:
                    file.close()
            finally:
                if old and not self._backup:
                    try:
                        os.unlink(old)
                    except OSError:
                        pass
                self._is_stdin = False

    def readline(self) -> str:
        while True:
            if self._file is None:
                if not self._files:
                    return ""
                self._open_next()
            file = self._file
            line = "" if file is None else file.readline()
            if line:
                self._count += 1
                return line
            self.nextfile()

    def _open_next(self) -> None:
        name = self._files.pop(0)
        self._before += self._count
        self._count = 0
        self._filename = name
        if name == "-":
            self._filename = "<stdin>"
            self._file = sys.stdin
            self._is_stdin = True
        elif self._inplace:
            self._old = old = name + (self._backup or ".bak")
            try:
                os.unlink(old)
            except OSError:
                pass
            os.rename(name, old)
            self._file = open(old, encoding=self._encoding, errors=self._errors)
            self._output = output = open(name, "w", encoding=self._encoding, errors=self._errors)
            try:
                os.chmod(name, os.stat(old).st_mode & 0o7777)
            except OSError:
                pass
            _send_output(output)
        elif self._openhook is not None:
            self._file = self._openhook(name, "r")
        else:
            self._file = open(name, encoding=self._encoding, errors=self._errors)

    def filename(self) -> str | None:
        return self._filename

    def lineno(self) -> int:
        return self._before + self._count

    def filelineno(self) -> int:
        return self._count

    def fileno(self) -> int:
        return -1 if self._file is None else self._file.fileno()

    def isfirstline(self) -> bool:
        return self._count == 1

    def isstdin(self) -> bool:
        return self._is_stdin

_state: FileInput | None = None

def input(
    files: StrPath | list[str] | tuple[str, ...] | None = None, inplace: bool = False, backup: str = "", *,
    mode: str = "r", openhook: _Hook | None = None, encoding: str | None = None, errors: str | None = None,
) -> FileInput:
    global _state
    if _state is not None and _state._file is not None:
        raise RuntimeError("input() already active")
    _state = FileInput(files, inplace, backup, mode=mode, openhook=openhook, encoding=encoding, errors=errors)
    return _state

def _active() -> FileInput:
    if _state is None:
        raise RuntimeError("no active input()")
    return _state

def close() -> None:
    global _state
    state = _state
    _state = None
    if state is not None:
        state.close()

def nextfile() -> None:
    _active().nextfile()

def filename() -> str | None:
    return _active().filename()

def lineno() -> int:
    return _active().lineno()

def filelineno() -> int:
    return _active().filelineno()

def fileno() -> int:
    return _active().fileno()

def isfirstline() -> bool:
    return _active().isfirstline()

def isstdin() -> bool:
    return _active().isstdin()

def hook_compressed(filename: str, mode: str, *, encoding: str | None = None, errors: str | None = None) -> TextIOBase:
    RefuseLater(mode == "r", "`fileinput` for bytes is not supported yet")
    ending = os.path.splitext(filename)[1]
    if ending == ".gz":
        return _open_gzip(filename, "rt", encoding=encoding, errors=errors)
    if ending == ".bz2":
        return _open_bz2(filename, "rt", encoding=encoding, errors=errors)
    return open(filename, encoding=encoding, errors=errors)

def hook_encoded(encoding: str, errors: str | None = None) -> Callable[[str, str], TextIOBase]:
    def openhook(filename: str, mode: str) -> TextIOBase:
        return open(filename, encoding=encoding, errors=errors)
    return openhook
