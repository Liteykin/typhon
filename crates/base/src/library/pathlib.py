# Later: Path.__init_subclass__ Path.parser PurePath.__init_subclass__ PurePath.parser PurePosixPath.__init_subclass__ mkdir(parent_mode) walk(on_error)
# Paths as objects. Each one only has its text, without parts that say nothing. Those here don't ask
# the system, and the files in the folder `pathlib` have the others.
import ntpath
import os
import posixpath
from errno import EINVAL, EXDEV
from fnmatch import _fits, _pieces
from io import BufferedRandom, BufferedReader, BufferedWriter, TextIOWrapper, open
from os import OsChange, OsNames, _walk
from os.path import abspath, expanduser, isdir, isfile, isjunction, islink, ismount, join, lexists, realpath, samefile
from os.path import sep, splitroot
from shutil import rmtree
from stat import S_IFBLK, S_IFCHR, S_IFDIR, S_IFIFO, S_IFLNK, S_IFMT, S_IFREG, S_IFSOCK
from typing import Iterator, Literal, Self, Sequence, StrPath, final
from urllib.parse import quote
from warnings import _deprecated_here

def ObjectTwin[T](x: T) -> T: ...

class UnsupportedOperation(NotImplementedError): pass

# What all paths can do without asking the system. Those of Windows are other in a few methods.
class PurePath:
    def __init__(self, *args: StrPath) -> None:
        self._text = posixpath._cleaned(posixpath.join("", *args))

    # One of the same class with another text.
    def _with(self, text: str) -> Self:
        path = ObjectTwin(self)
        path._text = text
        return path

    # What stands between two parts, and what a path of several texts is.
    def _sep(self) -> str:
        return "/"

    def _joined(self, paths: Sequence[str]) -> str:
        return posixpath._cleaned(posixpath.join("", *paths))

    # The text in which letters that don't make a difference are the same.
    def _folded(self) -> str:
        return self._text

    def __str__(self) -> str:
        return self._text

    def __fspath__(self) -> str:
        return self._text

    def __bytes__(self) -> bytes:
        return os.fsencode(self._text)

    def __repr__(self) -> str:
        return f"{type(self).__name__}({self.as_posix()!r})"

    def __hash__(self) -> int:
        return hash(self._folded())

    def __eq__(self, other: object) -> bool:
        return isinstance(other, PurePath) and self._folded() == other._folded() and self._sep() == other._sep()

    def _is_like(self, other: PurePath, sign: str) -> None:
        if self._sep() != other._sep():
            own, others = type(self).__name__, type(other).__name__
            raise TypeError(f"'{sign}' not supported between instances of '{own}' and '{others}'")

    def __lt__(self, other: PurePath) -> bool:
        self._is_like(other, "<")
        return self._folded().split(self._sep()) < other._folded().split(self._sep())

    def __le__(self, other: PurePath) -> bool:
        self._is_like(other, "<=")
        return self._folded().split(self._sep()) <= other._folded().split(self._sep())

    def __gt__(self, other: PurePath) -> bool:
        self._is_like(other, ">")
        return self._folded().split(self._sep()) > other._folded().split(self._sep())

    def __ge__(self, other: PurePath) -> bool:
        self._is_like(other, ">=")
        return self._folded().split(self._sep()) >= other._folded().split(self._sep())

    def __truediv__(self, key: str) -> Self:
        return self._with(self._joined([self._text, key]))

    def __truediv__(self, key: PurePath) -> Self:
        return self._with(self._joined([self._text, key._text if key._sep() == self._sep() else key.as_posix()]))

    def __rtruediv__(self, key: str) -> Self:
        return self._with(self._joined([key, self._text]))

    def joinpath(self, *pathsegments: StrPath) -> Self:
        return self._with(self._joined([self._text, *pathsegments]))

    def with_segments(self, *pathsegments: StrPath) -> Self:
        return self._with(self._joined(pathsegments))

    def _tail(self) -> list[str]:
        return [part for part in self._text.split("/") if part and part != "."]

    @property
    def drive(self) -> str:
        return ""

    @property
    def root(self) -> str:
        return posixpath.splitroot(self._text)[1]

    @property
    def anchor(self) -> str:
        return self.drive + self.root

    @property
    def parts(self) -> tuple[str, ...]:
        anchor = self.anchor
        return tuple([anchor, *self._tail()] if anchor else self._tail())

    @property
    def parent(self) -> Self:
        name = self.name
        return self._with(self._joined([self._text[:len(self._text) - len(name)]])) if name else self

    @property
    def parents(self) -> _Parents[Self]:
        return _Parents(self)

    @property
    def name(self) -> str:
        return "" if self._text == "." else self._text[self._text.rfind("/") + 1:]

    @property
    def stem(self) -> str:
        name = self.name
        return name[:len(name) - len(self.suffix)]

    @property
    def suffix(self) -> str:
        name = self.name.lstrip(".")
        dot = name.rfind(".")
        return "" if dot < 0 else name[dot:]

    @property
    def suffixes(self) -> list[str]:
        return ["." + part for part in self.name.lstrip(".").split(".")[1:]]

    def _is_name(self, name: str) -> bool:
        return name != "" and name != "." and "/" not in name

    def with_name(self, name: str) -> Self:
        if not self._is_name(name):
            raise ValueError(f"Invalid name {name!r}")
        if not self.name:
            raise ValueError(f"{self!r} has an empty name")
        return self._with(self._beside(name))

    # The text of something with this name in the same folder.
    def _beside(self, name: str) -> str:
        return self._text[:len(self._text) - len(self.name)] + name

    def with_stem(self, stem: str) -> Self:
        if self.suffix and not stem:
            raise ValueError(f"{self!r} has a non-empty suffix")
        return self.with_name(stem + self.suffix)

    def with_suffix(self, suffix: str) -> Self:
        if not self.stem:
            raise ValueError(f"{self!r} has an empty name")
        if suffix and not suffix.startswith("."):
            raise ValueError(f"Invalid suffix {suffix!r}")
        return self.with_name(self.stem + suffix)

    def is_absolute(self) -> bool:
        return self._text.startswith("/")

    def as_posix(self) -> str:
        return self._text

    def as_uri(self, _place: str = __place__) -> str:
        _deprecated_here("pathlib.PurePath.as_uri() is deprecated and scheduled for removal in Python 3.19. "
                         "Use pathlib.Path.as_uri().", _place)
        if not self.is_absolute():
            raise ValueError("relative path can't be expressed as a file URI")
        drive = self.drive
        if len(drive) == 2 and drive[1] == ":":
            return "file:///" + drive + quote(os.fsencode(self.as_posix()[2:]))
        return ("file:" if drive else "file://") + quote(os.fsencode(self.as_posix()))

    def _is_in(self, other: PurePath) -> bool:
        tail = other._tail_folded()
        return self.anchor.lower() == other.anchor.lower() and self._tail_folded()[:len(tail)] == tail

    def _tail_folded(self) -> list[str]:
        return self._with(self._folded())._tail()

    def is_relative_to(self, other: StrPath) -> bool:
        return self._is_in(self._with(self._joined([other])))

    def relative_to(self, other: StrPath, *, walk_up: bool = False) -> Self:
        base = self._with(self._joined([other]))
        above = base
        up: list[str] = []
        while not self._is_in(above):
            if not walk_up:
                raise ValueError(f"{self._text!r} is not in the subpath of {base._text!r}")
            if above.name == "..":
                raise ValueError(f"'..' segment in {base._text!r} cannot be walked")
            if not above.name:
                raise ValueError(f"{self._text!r} and {base._text!r} have different anchors")
            up.append("..")
            above = above.parent
        return self._with(self._joined([self._sep().join(["."] + up + self._tail()[len(above._tail()):])]))

    # Whether letters have to be the same, if nobody says it.
    def _is_exact(self, case_sensitive: bool | None) -> bool:
        return self._sep() == "/" if case_sensitive is None else case_sensitive

    def match(self, path_pattern: StrPath, *, case_sensitive: bool | None = None) -> bool:
        pattern = self._with(self._joined([path_pattern]))
        parts = self.parts[::-1]
        wanted = pattern.parts[::-1]
        if not wanted:
            raise ValueError("empty pattern")
        if len(parts) < len(wanted) or len(parts) > len(wanted) and pattern.anchor:
            return False
        is_exact = self._is_exact(case_sensitive)
        return all([_is_like(part, piece, self._sep(), is_exact) for part, piece in zip(parts, wanted)])

    def full_match(self, pattern: StrPath, *, case_sensitive: bool | None = None) -> bool:
        wanted = self._joined([pattern])
        parts = [] if self._text == "." else self._text.split(self._sep())
        pieces = [] if wanted == "." else wanted.split(self._sep())
        return _fits_all(parts, 0, pieces, 0, self._is_exact(case_sensitive))

def PurePath(path: PureWindowsPath, /, *args: StrPath) -> PurePath:
    return _own_pure(path.as_posix(), *args)

def PurePath(*args: StrPath) -> PurePath:
    return _own_pure(*args)

class PurePosixPath(PurePath): pass

def PurePosixPath(path: PureWindowsPath, /, *args: StrPath) -> PurePosixPath:
    return PurePosixPath(path.as_posix(), *args)

# The text has `\\` everywhere.
class PureWindowsPath(PurePath):
    def __init__(self, *args: StrPath) -> None:
        self._text = ntpath._cleaned(ntpath.join("", *args))

    def _sep(self) -> str:
        return "\\"

    def _joined(self, paths: Sequence[str]) -> str:
        return ntpath._cleaned(ntpath.join("", *paths))

    def _folded(self) -> str:
        return self._text.lower()

    def _tail(self) -> list[str]:
        rest = self._text[ntpath._drive_size(self._text):]
        return [part for part in rest.split("\\") if part and part != "."]

    @property
    def drive(self) -> str:
        return self._text[:ntpath._drive_size(self._text)]

    @property
    def root(self) -> str:
        return ntpath.splitroot(self._text)[1]

    @property
    def name(self) -> str:
        start = max(self._text.rfind("\\") + 1, ntpath._drive_size(self._text))
        return "" if self._text == "." else self._text[start:]

    def _is_name(self, name: str) -> bool:
        return name != "" and name != "." and "/" not in name and "\\" not in name

    # A name that starts like a drive isn't one after `.\\`.
    def _beside(self, name: str) -> str:
        return ntpath._cleaned((self._text[:len(self._text) - len(self.name)] or ".\\") + name)

    def is_absolute(self) -> bool:
        return ntpath.isabs(self._text)

    def as_posix(self) -> str:
        return self._text.replace("\\", "/")

class _Parents[P: PurePath]:
    def __init__(self, path: P) -> None:
        self._path = path
        self._size = len(path._tail())

    def __repr__(self) -> str:
        return f"<{type(self._path).__name__}.parents>"

    def __len__(self) -> int:
        return self._size

    def __getitem__(self, index: int) -> P:
        if index >= self._size or index < -self._size:
            raise IndexError(index)
        path = self._path
        for _ in range(index % self._size + 1):
            path = path.parent
        return path

    def __getitem__(self, index: slice) -> tuple[P, ...]:
        return tuple(list(self)[index])

    def __contains__(self, path: P) -> bool:
        return path in list(self)

    def __iter__(self) -> Iterator[P]:
        path = self._path
        while path.name:
            path = path.parent
            yield path

# How `re` compares letters if large and small ones are the same.
def _in_small(letter: str) -> str:
    large = letter.upper()
    return (large if len(large) == 1 else letter).lower()[0]

# A name and the pieces of a pattern, in one case if that makes no difference.
def _cased(name: str, is_exact: bool) -> str:
    return name if is_exact else "".join([_in_small(letter) for letter in name])

def _cased_pieces(pattern: str, is_exact: bool) -> list[str]:
    pieces = _pieces(pattern)
    if not is_exact:
        for place, piece in enumerate(pieces):
            codes = [code for at in range(1, len(piece), 2) for code in range(ord(piece[at]), ord(piece[at + 1]) + 1)]
            pieces[place] = piece[0] + "".join([_in_small(chr(code)) * 2 for code in codes])
    return pieces

# Whether one of the `parts` of a path fits such a part of a pattern. The first ones can have a
# separator in them, which only fits another one.
def _is_like(part: str, pattern: str, sep: str, is_exact: bool) -> bool:
    names = part.split(sep)
    wanted = pattern.split(sep)
    fits = [_fits(_cased(name, is_exact), _cased_pieces(one, is_exact)) for name, one in zip(names, wanted)]
    return len(names) == len(wanted) and all(fits)

# Whether these parts of a path fit those of a pattern, where `**` is any number of them.
def _fits_all(parts: list[str], at: int, pattern: list[str], place: int, is_exact: bool) -> bool:
    if place == len(pattern):
        return at == len(parts)
    if pattern[place] != "**":
        is_it = at < len(parts) and _fits(_cased(parts[at], is_exact), _cased_pieces(pattern[place], is_exact))
        return is_it and _fits_all(parts, at + 1, pattern, place + 1, is_exact)
    if place == len(pattern) - 1:
        return at < len(parts) or not parts
    if _fits_all(parts, at, pattern, place + 1, is_exact):
        return True
    # The root alone is no part.
    first = at + (2 if at < len(parts) and not parts[at] else 1)
    return any([_fits_all(parts, end, pattern, place + 1, is_exact) for end in range(first, len(parts))])
