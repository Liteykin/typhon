# Databases of bytes in files. Which kind a file is of can be seen in it.
import os
import sys
from dbm.dumb import _DumbDatabase, open as _open_dumb
from io import open as _open_file
from typing import Literal, StrPath

def RefuseLater(allowed: bool, text: str) -> None: ...

class _DbmError(Exception):
    __module__ = "dbm"

error = (_DbmError, OSError)

def _starts(path: str, size: int) -> bytes | None:
    try:
        with _open_file(path, "rb") as file:
            return file.read(size)
    except OSError:
        return None

def whichdb(filename: StrPath) -> str | None:
    if _starts(filename + ".pag", 0) is not None and _starts(filename + ".dir", 0) is not None:
        return "dbm.ndbm"
    RefuseLater(_starts(filename + ".db", 0) is None, "a database in the format of `dbm.ndbm` is not supported yet")
    if os.path.exists(filename + ".dat") and (first := _starts(filename + ".dir", 1)) is not None:
        if first in (b"", b"'", b'"'):
            return "dbm.dumb"
    start = _starts(filename, 16)
    if start is None:
        return None
    if start == b"SQLite format 3\0":
        return "dbm.sqlite3"
    if len(start) >= 4 and int.from_bytes(start[:4], sys.byteorder) in (0x13579ACE, 0x13579ACD, 0x13579ACF):
        return "dbm.gnu"
    return ""

def open(file: StrPath, flag: Literal["c", "n"], mode: int = 0o666) -> _DumbDatabase:
    RefuseLater(False, "making a new database is not supported yet; "
                "use `dbm.dumb.open`, or the flag \"w\" for a database that is there")
    return _open_dumb(file, flag, mode)

def open(file: StrPath, flag: str = "r", mode: int = 0o666) -> _DumbDatabase:
    kind = None if "n" in flag else whichdb(file)
    if kind is None and "c" not in flag and "n" not in flag:
        raise _DbmError("db file doesn't exist; use 'c' or 'n' flag to create a new db")
    if kind == "":
        raise _DbmError("db type could not be determined")
    RefuseLater(kind is not None, "a new database is not supported yet, unless `dbm.dumb.open` makes it")
    RefuseLater(kind == "dbm.dumb", "a database in another format than that of `dbm.dumb` is not supported yet")
    return _open_dumb(file, flag, mode)
