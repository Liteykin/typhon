
# The paths of files, which ask the system.
from errno import EINVAL, EXDEV
from io import BufferedRandom, BufferedReader, BufferedWriter, TextIOWrapper, open
from os import OsChange, OsNames, _walk
from os.path import abspath, expanduser, isdir, isfile, isjunction, islink, ismount, join, lexists, realpath, samefile
from os.path import sep, splitroot
from shutil import rmtree
from stat import S_IFBLK, S_IFCHR, S_IFDIR, S_IFIFO, S_IFLNK, S_IFMT, S_IFREG, S_IFSOCK
from typing import Literal, final

# What the system said about a file when somebody asked for the first time.
class _Info:
    def __init__(self, path: str) -> None:
        self._path = path
        # Of what is there in the end, and of the path itself, which can be a link.
        self._target: _Known | None = None
        self._own: _Known | None = None

    def __repr__(self) -> str:
        return f"<{_NAME}.info>"

    def _known(self, follow_symlinks: bool) -> _Known:
        known = self._target if follow_symlinks else self._own
        if known is None:
            known = _Known(self._path, follow_symlinks)
            if follow_symlinks:
                self._target = known
            else:
                self._own = known
        return known

    def exists(self, *, follow_symlinks: bool = True) -> bool:
        return self._known(follow_symlinks).details is not None

    def is_dir(self, *, follow_symlinks: bool = True) -> bool:
        return self._known(follow_symlinks).kind() == S_IFDIR

    def is_file(self, *, follow_symlinks: bool = True) -> bool:
        return self._known(follow_symlinks).kind() == S_IFREG

    def is_symlink(self) -> bool:
        return self._known(False).kind() == S_IFLNK

    # Gives another file the times and the permissions of this one.
    def _give_to(self, target: str, follow_symlinks: bool) -> None:
        details = self._known(follow_symlinks).details or os.stat(self._path, follow_symlinks=follow_symlinks)
        _give(target, details, follow_symlinks)

class _Known:
    def __init__(self, path: str, follow_symlinks: bool) -> None:
        self.details: os.stat_result | None = None
        try:
            self.details = os.stat(path, follow_symlinks=follow_symlinks)
        except (OSError, ValueError):
            pass

    def kind(self) -> int:
        return 0 if self.details is None else S_IFMT(self.details.st_mode)

# All that exist here are for this system.
class Path(_OwnPath):
    _info: _Info | None = None

    def _with(self, text: str) -> Self:
        path = ObjectTwin(self)
        path._text = text
        path._info = None
        return path

    @property
    def info(self) -> _Info:
        info = self._info
        if info is None:
            info = _Info(self._text)
            self._info = info
        return info

    @classmethod
    def cwd(cls) -> Path:
        return Path(os.getcwd())

    @classmethod
    def home(cls) -> Path:
        home = expanduser("~")
        if home == "~":
            raise RuntimeError("Could not determine home directory.")
        return Path(home)

    @classmethod
    def from_uri(cls, uri: str) -> Path:
        path = Path(_path_of(uri))
        if not path.is_absolute():
            raise ValueError(f"URI is not absolute: {uri!r}")
        return path

    def as_uri(self, _place: str = __place__) -> str:
        if not self.is_absolute():
            raise ValueError("relative paths can't be expressed as file URIs")
        return _uri_of(self._text)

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

    def is_mount(self) -> bool:
        return ismount(self._text)

    def is_junction(self) -> bool:
        return isjunction(self._text)

    # What the system says about the kind of a file, or 0 if there is none.
    def _kind(self) -> int:
        try:
            return S_IFMT(os.stat(self._text).st_mode)
        except (OSError, ValueError):
            return 0

    def is_block_device(self) -> bool:
        return self._kind() == S_IFBLK

    def is_char_device(self) -> bool:
        return self._kind() == S_IFCHR

    def is_fifo(self) -> bool:
        return self._kind() == S_IFIFO

    def is_socket(self) -> bool:
        return self._kind() == S_IFSOCK

    def owner(self, *, follow_symlinks: bool = True) -> str:
        return _owner_of(self._text, follow_symlinks)

    def group(self, *, follow_symlinks: bool = True) -> str:
        return _group_of(self._text, follow_symlinks)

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
        text = expanduser(self._text)
        if text.startswith("~"):
            raise RuntimeError("Could not determine home directory.")
        return Path(text)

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

    def walk(self, top_down: bool = True, *,
             follow_symlinks: bool = False) -> Iterator[tuple[Path, list[str], list[str]]]:
        for path, folders, files in _walk(self._text, top_down, follow_symlinks, follow_symlinks):
            yield Path(path), folders, files

    def glob(self, pattern: str, *, case_sensitive: bool | None = None,
             recurse_symlinks: bool = False) -> Iterator[Path]:
        drive, root, _ = splitroot(pattern)
        if drive or root:
            raise NotImplementedError("Non-relative patterns are unsupported")
        parts = [part for part in pattern.replace("/", sep).split(sep) if part and part != "."]
        if not parts:
            raise ValueError(f"Unacceptable pattern: {pattern!r}")
        if pattern.endswith(("/", sep)):
            parts.append("")
        start = "" if self._text == "." else join(self._text, "")
        is_exact, is_asked = self._is_exact(case_sensitive), case_sensitive is not None
        return (Path(path) for path in _found(start, parts, recurse_symlinks, is_exact, is_asked))

    def rglob(self, pattern: str, *, case_sensitive: bool | None = None,
              recurse_symlinks: bool = False) -> Iterator[Path]:
        return self.glob(join("**", pattern), case_sensitive=case_sensitive, recurse_symlinks=recurse_symlinks)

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

    def chmod(self, mode: int, *, follow_symlinks: bool = True) -> None:
        _set_mode(self._text, mode, follow_symlinks)

    def lchmod(self, mode: int) -> None:
        self.chmod(mode, follow_symlinks=False)

    def copy(self, target: StrPath, *, follow_symlinks: bool = True, preserve_metadata: bool = False) -> Path:
        path = Path(target)
        if self == path:
            raise _CopyError("Source and target are the same path", self, path)
        if self in path.parents:
            raise _CopyError("Source path is a parent of target path", self, path)
        self._copy(path, follow_symlinks, preserve_metadata)
        return path

    def _copy(self, target: Path, follow: bool, preserve: bool) -> None:
        if not follow and self.info.is_symlink():
            _copy_link(self, target)
            if preserve:
                self.info._give_to(target._text, False)
        elif self.info.is_dir():
            names = os.listdir(self._text)
            os.mkdir(target._text)
            for name in names:
                (self / name)._copy(target / name, follow, preserve)
            if preserve:
                self.info._give_to(target._text, True)
        else:
            _copy_file(self, target, preserve)

    def copy_into(self, target_dir: StrPath, *, follow_symlinks: bool = True, preserve_metadata: bool = False) -> Path:
        return self.copy(self._place_in(target_dir), follow_symlinks=follow_symlinks,
                         preserve_metadata=preserve_metadata)

    def _place_in(self, folder: str) -> Path:
        if not self.name:
            raise ValueError(f"{self!r} has an empty name")
        return Path(folder, self.name)

    def move(self, target: StrPath) -> Path:
        path = Path(target)
        _are_different(self, path)
        try:
            os.replace(self._text, path._text)
        except OSError as error:
            # Only a file system that both are on can do it.
            if error.errno != EXDEV:
                raise
            self.copy(path, follow_symlinks=False, preserve_metadata=True)
            if self.is_dir() and not self.is_symlink() and not self.is_junction():
                rmtree(self._text)
            else:
                self.unlink()
        return path

    def move_into(self, target_dir: StrPath) -> Path:
        return self.move(self._place_in(target_dir))

    def symlink_to(self, target: StrPath, target_is_directory: bool = False) -> None:
        os.symlink(target, self._text, target_is_directory)

    def hardlink_to(self, target: StrPath) -> None:
        os.link(target, self._text)

def Path(path: PureWindowsPath, /, *args: StrPath) -> Path:
    return _own(path.as_posix(), *args)

def Path(*args: StrPath) -> Path:
    return _own(*args)

@final
class PosixPath(Path):
    def __init__(self, *args: StrPath) -> None:
        _needs_own("PosixPath")
        super().__init__(*args)

@final
class WindowsPath(Path):
    def __init__(self, *args: StrPath) -> None:
        _needs_own("WindowsPath")
        super().__init__(*args)

def _needs_own(name: str) -> None:
    if name != _NAME:
        raise UnsupportedOperation(f"cannot instantiate '{name}' on your system")

class _CopyError(OSError):
    def __init__(self, text: str, source: Path, target: Path) -> None:
        super().__init__(EINVAL, text)
        self._about = text
        self._source, self._target = str(source), str(target)

    @property
    def filename(self) -> str | None:
        return self._source

    @property
    def filename2(self) -> str | None:
        return self._target

    def __str__(self) -> str:
        return f"[Errno {EINVAL}] {self._about}: {self._source!r} -> {self._target!r}"

def _are_different(source: Path, target: Path) -> None:
    old, new = source.info._known(True).details, target.info._known(True).details
    if old is not None and new is not None and (old.st_dev, old.st_ino) == (new.st_dev, new.st_ino):
        raise _CopyError("Source and target are the same file", source, target)

# Everything that fits a pattern, in the order in which Python finds it. If somebody asked for one
# or the other way to compare letters, a name without any `*` is looked for in its folder too.
def _found(path: str, parts: list[str], follow: bool, is_exact: bool, is_asked: bool) -> Iterator[str]:
    # What is still to do, and the next one is the last: a path with what is left of the pattern
    # for it. For a `**`, it is a folder with the pattern for what is in it, from some letter on.
    todo: list[tuple[str, list[str], bool, list[str], int]] = [(path, parts, False, [], 0)]
    while todo:
        path, parts, is_there, pattern, start = todo.pop()
        inner: list[tuple[str, list[str], bool, list[str], int]] = []
        if pattern:
            for entry in _entries(path):
                inside = join(path, entry[1:])
                is_folder = _is_folder(entry, inside, follow)
                if not is_folder and parts:
                    continue
                is_it = len(pattern) == 1 or _fits_all(inside[start:].split(sep), 0, pattern, 0, is_exact)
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
        elif any([sign in parts[0] for sign in "*?["]) or is_asked and parts[0] not in ("", ".."):
            pieces, rest = _cased_pieces(parts[0], is_exact), parts[1:]
            for entry in _entries(path):
                inside = path + entry[1:]
                if _fits(_cased(entry[1:], is_exact), pieces) and (not rest or _is_folder(entry, inside, True)):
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
