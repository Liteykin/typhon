# A database of bytes in two files: one with the values, and one that says where each of them is.
import os
from builtins.bytes import _bytes_decode, _str_encode
from io import open as _open_file
from typing import Iterable, Iterator, Literal, Mapping, Self, StrPath, final

def RefuseLater(allowed: bool, text: str) -> None: ...

error = OSError

# Each value starts at a multiple of this.
_BLOCK = 512

def _as_bytes(data: str | bytes) -> bytes:
    return data.encode() if isinstance(data, str) else data

def _blocks(size: int) -> int:
    return (size + _BLOCK - 1) // _BLOCK

# A line of the index: the key as `repr` shows it, and where its value starts and how long it is.
def _entry(line: str) -> tuple[bytes, tuple[int, int]]:
    is_known = line[:1] in ("'", '"') and line.endswith(")")
    RefuseLater(is_known, "an index that `dbm.dumb` didn't write is not supported yet")
    end = line.rfind(line[0])
    place = line[end + 1:].removeprefix(", (").removesuffix(")").split(", ")
    is_known = end > 0 and len(place) == 2 and place[0].isdecimal() and place[1].isdecimal()
    RefuseLater(is_known, "an index that `dbm.dumb` didn't write is not supported yet")
    return _str_encode(_unquoted(line[1:end]), "latin-1"), (int(place[0]), int(place[1]))

def _unquoted(shown: str) -> str:
    parts = shown.split("\\")
    text = [parts[0]]
    at = 1
    while at < len(parts):
        part = parts[at]
        if part.startswith("x"):
            text.append(chr(int(part[1:3], 16)) + part[3:])
        elif part:
            text.append({"n": "\n", "r": "\r", "t": "\t"}.get(part[0], part[0]) + part[1:])
        else:
            # The part after two of them is plain text.
            at += 1
            text.append("\\" + parts[at])
        at += 1
    return "".join(text)

@final
class _DumbDatabase:
    def __init__(self, path: str, mode: int, flag: str) -> None:
        self._mode = mode
        self._is_fixed = flag == "r"
        self._index_file, self._value_file, self._old_file = path + ".dir", path + ".dat", path + ".bak"
        self._index: dict[bytes, tuple[int, int]] = {}
        self._is_open = True
        self._is_changed = False

    # Reads what is there, or starts anew.
    def _load(self, flag: str) -> None:
        is_new = flag in ("c", "n")
        if flag == "n":
            for name in (self._value_file, self._old_file, self._index_file):
                try:
                    os.remove(name)
                except OSError:
                    pass
        try:
            _open_file(self._value_file, "rb").close()
        except OSError:
            if not is_new:
                raise
            self._write(self._value_file, b"")
        try:
            with _open_file(self._index_file, "rb") as file:
                lines = _bytes_decode(file.read(), "latin-1").split("\n")
        except OSError:
            if not is_new:
                raise
            self._write(self._index_file, b"")
        else:
            for line in lines:
                if line:
                    key, place = _entry(line.removesuffix("\r"))
                    self._index[key] = place

    def _write(self, name: str, data: bytes) -> None:
        with _open_file(name, "wb") as file:
            os.chmod(name, self._mode)
            file.write(data)

    def _line(self, key: bytes) -> bytes:
        return _str_encode(f"{_bytes_decode(key, 'latin-1')!r}, {self._index[key]!r}{os.linesep}", "latin-1")

    def _needs_open(self) -> None:
        if not self._is_open:
            raise OSError("DBM object has already been closed")

    def _needs_changes(self) -> None:
        if self._is_fixed:
            raise OSError("The database is opened for reading only")

    def sync(self) -> None:
        if not self._is_open or not self._is_changed:
            return
        try:
            os.unlink(self._old_file)
        except OSError:
            pass
        try:
            os.rename(self._index_file, self._old_file)
        except OSError:
            pass
        self._write(self._index_file, b"".join([self._line(key) for key in self._index]))
        self._is_changed = False

    def __getitem__(self, key: str | bytes) -> bytes:
        self._needs_open()
        at, size = self._index[_as_bytes(key)]
        with _open_file(self._value_file, "rb") as file:
            file.seek(at)
            return file.read(size)

    def __setitem__(self, key: str | bytes, value: str | bytes) -> None:
        self._needs_changes()
        name, data = _as_bytes(key), _as_bytes(value)
        self._needs_open()
        self._is_changed = True
        is_new = name not in self._index
        at, size = (0, 0) if is_new else self._index[name]
        with _open_file(self._value_file, "rb+") as file:
            if is_new or _blocks(len(data)) > _blocks(size):
                end = file.seek(0, 2)
                at = _blocks(end) * _BLOCK
                file.write(bytes(at - end))
            else:
                file.seek(at)
            file.write(data)
        self._index[name] = (at, len(data))
        if is_new:
            with _open_file(self._index_file, "ab") as file:
                os.chmod(self._index_file, self._mode)
                file.write(self._line(name))

    def __delitem__(self, key: str | bytes) -> None:
        self._needs_changes()
        name = _as_bytes(key)
        self._needs_open()
        self._is_changed = True
        del self._index[name]
        self.sync()

    def __contains__(self, key: str | bytes) -> bool:
        self._needs_open()
        return _as_bytes(key) in self._index

    def __len__(self) -> int:
        self._needs_open()
        return len(self._index)

    def __iter__(self) -> Iterator[bytes]:
        return iter(self.keys())

    def iterkeys(self) -> Iterator[bytes]:
        return iter(self.keys())

    def keys(self) -> list[bytes]:
        self._needs_open()
        return list(self._index)

    def items(self) -> list[tuple[bytes, bytes]]:
        return [(key, self[key]) for key in self.keys()]

    def values(self) -> list[bytes]:
        return [self[key] for key in self.keys()]

    def get(self, key: str | bytes, default: bytes) -> bytes:
        return self[key] if key in self else default

    def get(self, key: str | bytes, default: Literal[None] = None) -> bytes | None:
        return self[key] if key in self else None

    def setdefault(self, key: str | bytes, default: bytes) -> bytes:
        if key in self:
            return self[key]
        self[key] = default
        return default

    def pop(self, key: str | bytes) -> bytes:
        value = self[key]
        del self[key]
        return value

    def pop(self, key: str | bytes, default: bytes) -> bytes:
        return self.pop(key) if key in self else default

    def popitem(self) -> tuple[bytes, bytes]:
        for key in self.keys():
            return key, self.pop(key)
        raise KeyError()

    def clear(self) -> None:
        for key in self.keys():
            del self[key]

    def update(self, other: Mapping[str, str], /) -> None:
        for key in other:
            self[key] = other[key]

    def update(self, other: Mapping[str, bytes], /) -> None:
        for key in other:
            self[key] = other[key]

    def update(self, other: Mapping[bytes, bytes], /) -> None:
        for key in other:
            self[key] = other[key]

    def close(self) -> None:
        self.sync()
        self._is_open = False
        self._index = {}

    def __del__(self) -> None:
        self.close()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *args: object) -> None:
        self.close()

    # Puts the values one after another, without what nobody needs any longer.
    def reorganize(self) -> None:
        self._needs_changes()
        self._needs_open()
        self.sync()
        end = 0
        with _open_file(self._value_file, "rb+") as file:
            for key in sorted(self._index, key=lambda key: self._index[key][0]):
                at, size = self._index[key]
                file.seek(at)
                data = file.read(size)
                file.seek(end)
                file.write(data)
                self._index[key] = (end, size)
                end += _blocks(size) * _BLOCK
            file.truncate(end)
        self._is_changed = True
        self.sync()

def open(file: StrPath, flag: str = "c", mode: int = 0o666) -> _DumbDatabase:
    mask = os.umask(0)
    os.umask(mask)
    if flag not in ("r", "w", "c", "n"):
        raise ValueError("Flag must be one of 'r', 'w', 'c', or 'n'")
    database = _DumbDatabase(file, mode & ~mask, flag)
    database._load(flag)
    return database
