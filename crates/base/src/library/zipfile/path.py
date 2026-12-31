# The entries of an archive as paths.
import pathlib
import re
from io import TextIOWrapper, _text_wrapper
from posixpath import dirname, join, relpath
from typing import Iterator, Literal, StrPath, final
from zipfile import ZipExtFile, ZipFile, _ZipWriteFile
def RefuseLater(allowed: bool, text: str) -> None: ...

# A pattern of `glob` as one of `re`. A star that stands alone is one letter at least.
def _translated(pattern: str) -> str:
    parts = pattern.split("/")
    if any(["**" in part and part != "**" for part in parts]):
        raise ValueError("** must appear alone in a path segment")
    pattern = "/".join(["?*" if part == "*" else part for part in parts])
    found = ""
    at = 0
    while at < len(pattern):
        start = pattern.find("[", at)
        end = pattern.find("]", start + 1) if start >= 0 else -1
        text = pattern[at:] if end < 0 else pattern[at:start]
        found += re.escape(text).replace("\\*\\*", ".*").replace("\\*", "[^/]*").replace("\\?", "[^/]")
        if end < 0:
            break
        found += pattern[start:end + 1]
        at = end + 1
    return found

@final
class Path:
    __module__ = "zipfile._path"

    def __init__(self, root: ZipFile | StrPath, at: str = "") -> None:
        self.root = root if isinstance(root, ZipFile) else ZipFile(root)
        self.root._add_folders()
        self.at = at

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Path) and self.root is other.root and self.at == other.at

    def __hash__(self) -> int:
        return hash((id(self.root), self.at))

    def _check(self, is_reading: bool) -> None:
        if self.is_dir():
            raise IsADirectoryError(self)
        if is_reading and not self.exists():
            raise FileNotFoundError(self)

    def open(
        self, mode: Literal["r", "rt", "tr"] = "r", encoding: str | None = None, errors: str | None = None,
        newline: str | None = None, line_buffering: bool = False, write_through: bool = False, *,
        pwd: bytes | None = None,
    ) -> TextIOWrapper:
        self._check(True)
        file = self.root.open(self.at, "r", pwd)
        return _text_wrapper(file, encoding, errors, newline, line_buffering, write_through)

    def open(
        self, mode: Literal["w", "wt", "tw"], encoding: str | None = None, errors: str | None = None,
        newline: str | None = None, line_buffering: bool = False, write_through: bool = False, *,
        pwd: bytes | None = None,
    ) -> TextIOWrapper:
        self._check(False)
        file = self.root.open(self.at, "w", pwd)
        return _text_wrapper(file, encoding, errors, newline, line_buffering, write_through)

    def open(self, mode: Literal["rb", "br"], *, pwd: bytes | None = None) -> ZipExtFile:
        self._check(True)
        return self.root.open(self.at, "r", pwd)

    def open(self, mode: Literal["wb", "bw"], *, pwd: bytes | None = None) -> _ZipWriteFile:
        self._check(False)
        return self.root.open(self.at, "w", pwd)

    def _base(self) -> pathlib.PurePosixPath:
        return pathlib.PurePosixPath(self.at if self.at else str(self.filename))

    @property
    def name(self) -> str:
        return self._base().name

    @property
    def suffix(self) -> str:
        return self._base().suffix

    @property
    def suffixes(self) -> list[str]:
        return self._base().suffixes

    @property
    def stem(self) -> str:
        return self._base().stem

    @property
    def filename(self) -> pathlib.Path:
        path = self.root.filename
        if path is None:
            wanted = "a str or an os.PathLike object where __fspath__ returns a str"
            raise TypeError(f"argument should be {wanted}, not 'NoneType'")
        return pathlib.Path(path).joinpath(self.at)

    def read_text(self, encoding: str | None = None, errors: str | None = None, newline: str | None = None) -> str:
        with self.open("r", encoding, errors, newline) as file:
            return file.read()

    def read_bytes(self) -> bytes:
        with self.open("rb") as file:
            return file.read()

    def is_dir(self) -> bool:
        return not self.at or self.at.endswith("/")

    def is_file(self) -> bool:
        return self.exists() and not self.is_dir()

    def exists(self) -> bool:
        return self.at in self.root._all_names()

    def iterdir(self) -> Iterator["Path"]:
        if not self.is_dir():
            raise ValueError("Can't listdir a file")
        above = self.at.rstrip("/")
        return iter([Path(self.root, at) for at in self.root.namelist() if dirname(at.rstrip("/")) == above])

    def match(self, path_pattern: str) -> bool:
        return pathlib.PurePosixPath(self.at).match(path_pattern)

    def is_symlink(self) -> bool:
        return self.root.getinfo(self.at).external_attr >> 28 == 0o12

    def glob(self, pattern: str) -> Iterator["Path"]:
        if not pattern:
            raise ValueError(f"Unacceptable pattern: {pattern!r}")
        wanted = re.compile(f"{re.escape(self.at)}(?s:{_translated(pattern)}[/]?)\\Z")
        return iter([Path(self.root, at) for at in self.root.namelist() if wanted.fullmatch(at)])

    def rglob(self, pattern: str) -> Iterator["Path"]:
        return self.glob(f"**/{pattern}")

    def relative_to(self, other: "Path", *extra: str) -> str:
        return relpath(str(self), str(other.joinpath(*extra)))

    def __str__(self) -> str:
        root = ":zipfile:" if self.root.filename is None else self.root.filename
        return join(root, self.at) if self.at else root

    def __repr__(self) -> str:
        return f"Path({self.root.filename!r}, {self.at!r})"

    def joinpath(self, *other: str) -> "Path":
        path = self.at
        for part in other:
            path = join(path, part)
        names = self.root._all_names()
        return Path(self.root, path + "/" if path not in names and path + "/" in names else path)

    def __truediv__(self, other: str) -> "Path":
        return self.joinpath(other)

    @property
    def parent(self) -> "Path | pathlib.Path":
        if not self.at:
            return self.filename.parent
        above = dirname(self.at.rstrip("/"))
        return Path(self.root, above + "/" if above else "")
