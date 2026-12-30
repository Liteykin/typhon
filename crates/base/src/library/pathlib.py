# Later: PurePath PurePosixPath PureWindowsPath PosixPath WindowsPath UnsupportedOperation Path.__init_subclass__ Path.as_uri Path.copy Path.copy_into Path.from_uri Path.group Path.info Path.is_block_device Path.is_char_device Path.is_fifo Path.is_junction Path.is_mount Path.is_socket Path.lchmod Path.move Path.move_into Path.owner Path.parser chmod(follow_symlinks) full_match(case_sensitive) glob(case_sensitive) match(case_sensitive) mkdir(parent_mode) rglob(case_sensitive) walk(on_error)
# Paths as objects. Each one only has its text, without parts that say nothing.
import os
from fnmatch import _fits, _pieces
from io import BufferedRandom, BufferedReader, BufferedWriter, TextIOWrapper, open
from os import OsChange, OsNames, _walk
from os.path import _cleaned, _drive_size, _in_one_case, abspath, expanduser, isabs, isdir, isfile, islink, join
from os.path import lexists, realpath, samefile, sep, splitroot
from typing import Iterator, Literal, StrPath, final

_IS_WINDOWS = sep == "\\"

class Path:
    def __init__(self, _text: str) -> None:
        self._text = _text

    @classmethod
    def cwd(cls) -> Path:
        return Path(os.getcwd())

    @classmethod
    def home(cls) -> Path:
        home = expanduser("~")
        if home == "~":
            raise RuntimeError("Could not determine home directory.")
        return Path(home)

    def __str__(self) -> str:
        return self._text

    def __fspath__(self) -> str:
        return self._text

    def __bytes__(self) -> bytes:
        return self._text.encode()

    def __repr__(self) -> str:
        return f"{_NAME}({self.as_posix()!r})"

    def __hash__(self) -> int:
        return hash(_in_one_case(self._text))

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Path) and _in_one_case(self._text) == _in_one_case(other._text)

    def _words(self) -> list[str]:
        return _in_one_case(self._text).split(sep)

    def __lt__(self, other: Path) -> bool:
        return self._words() < other._words()

    def __le__(self, other: Path) -> bool:
        return self._words() <= other._words()

    def __gt__(self, other: Path) -> bool:
        return self._words() > other._words()

    def __ge__(self, other: Path) -> bool:
        return self._words() >= other._words()

    def __truediv__(self, key: str | Path) -> Path:
        return Path(self._text, key)

    def __rtruediv__(self, key: str) -> Path:
        return Path(key, self._text)

    def joinpath(self, *pathsegments: StrPath) -> Path:
        return Path(self._text, *pathsegments)

    def with_segments(self, *pathsegments: StrPath) -> Path:
        return Path(*pathsegments)

    def _tail(self) -> list[str]:
        return [part for part in self._text[_drive_size(self._text):].split(sep) if part and part != "."]

    @property
    def drive(self) -> str:
        return self._text[:_drive_size(self._text)]

    @property
    def root(self) -> str:
        return splitroot(self._text)[1]

    @property
    def anchor(self) -> str:
        return self.drive + self.root

    @property
    def parts(self) -> tuple[str, ...]:
        anchor = self.anchor
        return tuple([anchor, *self._tail()] if anchor else self._tail())

    @property
    def parent(self) -> Path:
        name = self.name
        return Path(self._text[:len(self._text) - len(name)]) if name else self

    @property
    def parents(self) -> _Parents:
        return _Parents(self)

    @property
    def name(self) -> str:
        start = max(self._text.rfind(sep) + 1, _drive_size(self._text))
        return "" if self._text == "." else self._text[start:]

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

    def with_name(self, name: str) -> Path:
        if not name or sep in name or "/" in name or name == ".":
            raise ValueError(f"Invalid name {name!r}")
        if not self.name:
            raise ValueError(f"{self!r} has an empty name")
        return Path((self._text[:len(self._text) - len(self.name)] or "./") + name)

    def with_stem(self, stem: str) -> Path:
        if self.suffix and not stem:
            raise ValueError(f"{self!r} has a non-empty suffix")
        return self.with_name(stem + self.suffix)

    def with_suffix(self, suffix: str) -> Path:
        if not self.stem:
            raise ValueError(f"{self!r} has an empty name")
        if suffix and not suffix.startswith("."):
            raise ValueError(f"Invalid suffix {suffix!r}")
        return self.with_name(self.stem + suffix)

    def is_absolute(self) -> bool:
        return isabs(self._text)

    def as_posix(self) -> str:
        return self._text.replace(sep, "/")

    def _is_in(self, other: Path) -> bool:
        words = [_in_one_case(part) for part in other.parts]
        is_in = [_in_one_case(part) for part in self.parts[:len(words)]] == words
        return is_in and (len(words) > 0 or not self.anchor)

    def is_relative_to(self, other: StrPath) -> bool:
        return self._is_in(Path(other))

    def relative_to(self, other: StrPath, *, walk_up: bool = False) -> Path:
        base = Path(other)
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
        return Path("./" + sep.join(up + self._tail()[len(above._tail()):]))

    def match(self, path_pattern: StrPath) -> bool:
        pattern = Path(path_pattern)
        parts = self.parts[::-1]
        wanted = pattern.parts[::-1]
        if not wanted:
            raise ValueError("empty pattern")
        if len(parts) < len(wanted) or len(parts) > len(wanted) and pattern.anchor:
            return False
        return all([_is_like(part, piece) for part, piece in zip(parts, wanted)])

    def full_match(self, pattern: StrPath) -> bool:
        wanted = _cleaned(pattern)
        parts = [] if self._text == "." else self._text.split(sep)
        return _fits_all(parts, 0, [] if wanted == "." else wanted.split(sep), 0)

    def stat(self, *, follow_symlinks: bool = True) -> os.stat_result:
        return os.stat(self._text, follow_symlinks=follow_symlinks)

    def lstat(self) -> os.stat_result:
        return os.lstat(self._text)

    def exists(self, *, follow_symlinks: bool = True) -> bool:
        return os.path.exists(self._text) if follow_symlinks else lexists(self._text)

    def is_dir(self, *, follow_symlinks: bool = True) -> bool:
        return isdir(self._text) and (follow_symlinks or not islink(self._text))

    def is_file(self, *, follow_symlinks: bool = True) -> bool:
        return isfile(self._text) and (follow_symlinks or not islink(self._text))

    def is_symlink(self) -> bool:
        return islink(self._text)

    def samefile(self, other_path: StrPath) -> bool:
        return samefile(self._text, other_path)

    def absolute(self) -> Path:
        if self.is_absolute():
            return self
        # Each drive has a folder of its own that such a path starts from.
        return Path(abspath(self.drive) if self.drive else os.getcwd(), self._text)

    def resolve(self, strict: bool = False) -> Path:
        return Path(realpath(self._text, strict=strict))

    def readlink(self) -> Path:
        return Path(os.readlink(self._text))

    def expanduser(self) -> Path:
        if not self._text.startswith("~"):
            return self
        first, _, rest = self._text.partition(sep)
        home = expanduser(first)
        if home.startswith("~"):
            raise RuntimeError("Could not determine home directory.")
        return Path(home + sep + rest)

    def open(self, mode: Literal["rb", "br"], buffering: int = -1) -> BufferedReader:
        return open(self._text, mode, buffering)

    def open(self, mode: Literal["wb", "bw", "ab", "ba", "xb", "bx"], buffering: int = -1) -> BufferedWriter:
        return open(self._text, mode, buffering)

    def open(self, mode: Literal[
        "rb+", "r+b", "br+", "b+r", "+rb", "+br", "wb+", "w+b", "bw+", "b+w", "+wb", "+bw",
        "ab+", "a+b", "ba+", "b+a", "+ab", "+ba", "xb+", "x+b", "bx+", "b+x", "+xb", "+bx"
    ], buffering: int = -1) -> BufferedRandom:
        return open(self._text, mode, buffering)

    def open(self, mode: str = "r", buffering: int = -1, encoding: str | None = None, errors: str | None = None,
             newline: str | None = None) -> TextIOWrapper:
        return open(self._text, mode, buffering, encoding, errors, newline)

    def read_text(self, encoding: str | None = None, errors: str | None = None, newline: str | None = None) -> str:
        with open(self._text, "r", -1, encoding, errors, newline) as file:
            return file.read()

    def read_bytes(self) -> bytes:
        with open(self._text, "rb") as file:
            return file.read()

    def write_bytes(self, data: bytes | bytearray) -> int:
        with open(self._text, "wb") as file:
            return file.write(data)

    def write_text(self, data: str, encoding: str | None = None, errors: str | None = None,
                   newline: str | None = None) -> int:
        with open(self._text, "w", -1, encoding, errors, newline) as file:
            return file.write(data)

    def iterdir(self) -> Iterator[Path]:
        names = os.listdir(self._text)
        return (self / name for name in names)

    def walk(self, top_down: bool = True, *, follow_symlinks: bool = False) -> Iterator[tuple[Path, list[str], list[str]]]:
        for path, folders, files in _walk(self._text, top_down, follow_symlinks, follow_symlinks):
            yield Path(path), folders, files

    def glob(self, pattern: str, *, recurse_symlinks: bool = False) -> Iterator[Path]:
        drive, root, _ = splitroot(pattern)
        if drive or root:
            raise NotImplementedError("Non-relative patterns are unsupported")
        parts = [part for part in pattern.replace("/", sep).split(sep) if part and part != "."]
        if not parts:
            raise ValueError(f"Unacceptable pattern: {pattern!r}")
        if pattern.endswith(("/", sep)):
            parts.append("")
        start = "" if self._text == "." else join(self._text, "")
        return (Path(path) for path in _found(start, parts, False, recurse_symlinks))

    def rglob(self, pattern: str, *, recurse_symlinks: bool = False) -> Iterator[Path]:
        return self.glob(join("**", pattern), recurse_symlinks=recurse_symlinks)

    def mkdir(self, mode: int = 0o777, parents: bool = False, exist_ok: bool = False) -> None:
        try:
            os.mkdir(self._text, mode)
        except FileNotFoundError:
            if not parents or not self.name:
                raise
            self.parent.mkdir(parents=True, exist_ok=True)
            self.mkdir(mode, False, exist_ok)
        except OSError:
            if not exist_ok or not self.is_dir():
                raise

    def touch(self, mode: int = 0o666, exist_ok: bool = True) -> None:
        if exist_ok:
            try:
                OsChange(self._text, 5, 0)
                return
            except OSError:
                pass
        OsChange(self._text, 6 if exist_ok else 7, mode)

    def unlink(self, missing_ok: bool = False) -> None:
        try:
            os.unlink(self._text)
        except FileNotFoundError:
            if not missing_ok:
                raise

    def rmdir(self) -> None:
        os.rmdir(self._text)

    def rename(self, target: StrPath) -> Path:
        os.rename(self._text, target)
        return Path(target)

    def replace(self, target: StrPath) -> Path:
        os.replace(self._text, target)
        return Path(target)

    def chmod(self, mode: int) -> None:
        os.chmod(self._text, mode)

    def symlink_to(self, target: StrPath, target_is_directory: bool = False) -> None:
        os.symlink(target, self._text, target_is_directory)

    def hardlink_to(self, target: StrPath) -> None:
        os.link(target, self._text)

def Path(*args: StrPath) -> Path:
    text = _cleaned(join("", *args))
    return WindowsPath(text) if _IS_WINDOWS else PosixPath(text)

@final
class PosixPath(Path): pass

@final
class WindowsPath(Path): pass

_NAME = "WindowsPath" if _IS_WINDOWS else "PosixPath"

class _Parents:
    def __init__(self, path: Path) -> None:
        self._path = path
        self._size = len(path._tail())

    def __repr__(self) -> str:
        return f"<{_NAME}.parents>"

    def __len__(self) -> int:
        return self._size

    def __getitem__(self, index: int) -> Path:
        if index >= self._size or index < -self._size:
            raise IndexError(index)
        path = self._path
        for _ in range(index % self._size + 1):
            path = path.parent
        return path

    def __contains__(self, path: Path) -> bool:
        return path in list(self)

    def __iter__(self) -> Iterator[Path]:
        path = self._path
        while path.name:
            path = path.parent
            yield path

# On Windows, `re` looks for letters in this case.
def _in_small(letter: str) -> str:
    large = letter.upper()
    return (large if len(large) == 1 else letter).lower()[0]

# A name and the pieces of a pattern as the system compares them.
def _name_here(name: str) -> str:
    return "".join([_in_small(letter) for letter in name]) if _IS_WINDOWS else name

def _pieces_here(pattern: str) -> list[str]:
    pieces = _pieces(pattern)
    if _IS_WINDOWS:
        for place, piece in enumerate(pieces):
            letters = [chr(code) for at in range(1, len(piece), 2) for code in range(ord(piece[at]), ord(piece[at + 1]) + 1)]
            pieces[place] = piece[0] + "".join([_in_small(letter) * 2 for letter in letters])
    return pieces

# Whether one of the `parts` of a path fits such a part of a pattern. The first ones can have a
# separator in them, which only fits another one.
def _is_like(part: str, pattern: str) -> bool:
    names = part.split(sep)
    wanted = pattern.split(sep)
    fits = [_fits(_name_here(name), _pieces_here(one)) for name, one in zip(names, wanted)]
    return len(names) == len(wanted) and all(fits)

# Whether these parts of a path fit those of a pattern, where `**` is any number of them.
def _fits_all(parts: list[str], at: int, pattern: list[str], place: int) -> bool:
    if place == len(pattern):
        return at == len(parts)
    if pattern[place] != "**":
        is_it = at < len(parts) and _is_like(parts[at], pattern[place])
        return is_it and _fits_all(parts, at + 1, pattern, place + 1)
    if place == len(pattern) - 1:
        return at < len(parts) or not parts
    if _fits_all(parts, at, pattern, place + 1):
        return True
    # The root alone is no part.
    first = at + (2 if at < len(parts) and not parts[at] else 1)
    return any([_fits_all(parts, end, pattern, place + 1) for end in range(first, len(parts))])

# Everything that fits what is left of a pattern, in the order in which Python finds it.
def _found(path: str, parts: list[str], is_there: bool, follow: bool) -> Iterator[str]:
    # What is still to do, and the next one is the last: a path with what is left of the pattern
    # for it. For a `**`, it is a folder with the pattern for what is in it, from some letter on.
    todo: list[tuple[str, list[str], bool, list[str], int]] = [(path, parts, is_there, [], 0)]
    while todo:
        path, parts, is_there, pattern, start = todo.pop()
        inner: list[tuple[str, list[str], bool, list[str], int]] = []
        if pattern:
            for entry in _entries(path):
                inside = join(path, entry[1:])
                is_folder = _is_folder(entry, inside, follow)
                if not is_folder and parts:
                    continue
                is_it = len(pattern) == 1 or _fits_all(inside[start:].split(sep), 0, pattern, 0)
                if parts:
                    inside += sep
                if is_it:
                    inner.append((inside, parts, True, [], 0))
                if is_folder:
                    todo.append((inside, parts, True, pattern, start))
        elif not parts:
            if is_there or lexists(path):
                yield path
        elif parts[0] == "**":
            rest = parts[1:]
            while rest and rest[0] == "**":
                rest = rest[1:]
            pattern = ["**"]
            while follow and rest and rest[0] not in ("", ".."):
                pattern.append(rest[0])
                rest = rest[1:]
            todo.append((path, rest, True, pattern, len(path)))
            if len(pattern) == 1:
                todo.append((path, rest, is_there, [], 0))
        elif "*" in parts[0] or "?" in parts[0] or "[" in parts[0]:
            pieces, rest = _pieces_here(parts[0]), parts[1:]
            for entry in _entries(path):
                inside = path + entry[1:]
                if _fits(_name_here(entry[1:]), pieces) and (not rest or _is_folder(entry, inside, True)):
                    inner.append((inside + (sep if rest else ""), rest, True, [], 0))
        else:
            part, rest = parts[0], parts[1:]
            todo.append((path + part + (sep if rest else ""), rest, is_there and part in ("", ".."), [], 0))
        todo += reversed(inner)

# What is in a folder, each with a letter for what it is.
def _entries(folder: str) -> list[str]:
    try:
        names = OsNames(folder or ".", 1)
    except OSError:
        return []
    return names.split("\0") if names else []

def _is_folder(entry: str, path: str, follow: bool) -> bool:
    return entry[0] == "d" or entry[0] in "l?" and isdir(path) and (follow or not islink(path))
