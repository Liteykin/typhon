# Later: Path.__init_subclass__ Path.parser PurePath.__init_subclass__ PurePath.parser PurePosixPath.__init_subclass__ mkdir(parent_mode) walk(on_error)
# Paths as objects. Each one only has its text, without parts that say nothing.
import ntpath
import os
import sys
from errno import EINVAL, EXDEV
from fnmatch import _fits, _pieces
from grp import getgrgid
from io import BufferedRandom, BufferedReader, BufferedWriter, TextIOWrapper, open
from os import OsChange, OsNames, _act_on, _walk
from os.path import expanduser, isdir, isfile, islink, ismount, join, lexists, realpath, samefile, splitroot
from pwd import getpwuid
from shutil import copyfileobj, rmtree
from stat import S_IFBLK, S_IFCHR, S_IFDIR, S_IFIFO, S_IFLNK, S_IFMT, S_IFREG, S_IFSOCK
from typing import Iterator, Literal, Self, Sequence, StrPath, final
from urllib.parse import quote, unquote_to_bytes, urlsplit
from warnings import _deprecated_here

def ObjectTwin[T](x: T) -> T: ...

class UnsupportedOperation(NotImplementedError): pass

# What all paths can do without asking the system. Those of Windows are other in a few methods.
class PurePath:
    def __init__(self, *args: StrPath) -> None:
        self._text = _clean(join("", *args))

    # One of the same class with another text.
    def _with(self, text: str) -> Self:
        path = ObjectTwin(self)
        path._text = text
        return path

    # What stands between two parts, and what a path of several texts is.
    def _sep(self) -> str:
        return "/"

    def _joined(self, paths: Sequence[str]) -> str:
        return _clean(join("", *paths))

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
        return splitroot(self._text)[1]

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
        return self._with(self._text[:len(self._text) - len(self.name)] + name)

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
        if not self._is_exact(case_sensitive):
            parts = tuple([part.lower() for part in parts])
            wanted = tuple([part.lower() for part in wanted])
        # Only the root is for the root.
        return all([part == piece if part == "/" else _fits(part, _pieces(piece))
                    for part, piece in zip(parts, wanted)])

    def full_match(self, pattern: StrPath, *, case_sensitive: bool | None = None) -> bool:
        wanted = self._joined([pattern])
        text = self._text
        if not self._is_exact(case_sensitive):
            wanted, text = wanted.lower(), text.lower()
        parts = [] if text == "." else text.split(self._sep())
        return _fits_all(parts, 0, [] if wanted == "." else wanted.split(self._sep()), 0)

def PurePath(path: PureWindowsPath, /, *args: StrPath) -> PurePath:
    return PurePosixPath(path.as_posix(), *args)

def PurePath(*args: StrPath) -> PurePath:
    return PurePosixPath(*args)

class PurePosixPath(PurePath): pass

def PurePosixPath(path: PureWindowsPath, /, *args: StrPath) -> PurePosixPath:
    return PurePosixPath(path.as_posix(), *args)

# The text has `\\` everywhere.
@final
class PureWindowsPath(PurePath):
    def __init__(self, *args: StrPath) -> None:
        self._text = _clean_for_windows(ntpath.join("", *args))

    def _sep(self) -> str:
        return "\\"

    def _joined(self, paths: Sequence[str]) -> str:
        return _clean_for_windows(ntpath.join("", *paths))

    def _folded(self) -> str:
        return self._text.lower()

    def _tail(self) -> list[str]:
        return [part for part in ntpath.splitroot(self._text)[2].split("\\") if part and part != "."]

    @property
    def drive(self) -> str:
        return ntpath.splitroot(self._text)[0]

    @property
    def root(self) -> str:
        return ntpath.splitroot(self._text)[1]

    @property
    def name(self) -> str:
        tail = self._tail()
        return tail[-1] if tail else ""

    def _is_name(self, name: str) -> bool:
        return name != "" and name != "." and "/" not in name and "\\" not in name

    def with_name(self, name: str) -> PureWindowsPath:
        if not self._is_name(name):
            raise ValueError(f"Invalid name {name!r}")
        if not self.name:
            raise ValueError(f"{self!r} has an empty name")
        return self._with(_of_windows(self.anchor, self._tail()[:-1] + [name]))

    def is_absolute(self) -> bool:
        return ntpath.isabs(self._text)

    def as_posix(self) -> str:
        return self._text.replace("\\", "/")

def _clean_for_windows(path: str) -> str:
    path = path.replace("/", "\\")
    drive, root, rest = ntpath.splitroot(path)
    # The name of a server and a folder on it is a root, even if nothing follows.
    if not root and drive.startswith("\\") and not drive.endswith("\\"):
        parts = drive.split("\\")
        if len(parts) == 4 and parts[2] not in "?." or len(parts) == 6:
            root = "\\"
    return _of_windows(drive + root, [part for part in rest.split("\\") if part and part != "."])

def _of_windows(anchor: str, tail: list[str]) -> str:
    # `./c:x` isn't on another drive.
    if not anchor and tail and ntpath.splitroot(tail[0])[0]:
        tail = [".", *tail]
    return anchor + "\\".join(tail) or "."

# What the system said about a file when somebody asked for the first time.
class _Info:
    def __init__(self, path: str) -> None:
        self._path = path
        # Of what is there in the end, and of the path itself, which can be a link.
        self._target: _Known | None = None
        self._own: _Known | None = None

    def __repr__(self) -> str:
        return "<PosixPath.info>"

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
        os.utime(target, ns=(details.st_atime_ns, details.st_mtime_ns), follow_symlinks=follow_symlinks)
        if follow_symlinks:
            os.chmod(target, details.st_mode & 0o7777)
        elif sys.platform == "darwin":
            _change_link(target, details.st_mode & 0o7777)

class _Known:
    def __init__(self, path: str, follow_symlinks: bool) -> None:
        self.details: os.stat_result | None = None
        try:
            self.details = os.stat(path, follow_symlinks=follow_symlinks)
        except (OSError, ValueError):
            pass

    def kind(self) -> int:
        return 0 if self.details is None else S_IFMT(self.details.st_mode)

# Changes the permissions of a link itself, which only some systems have.
def _change_link(path: str, mode: int) -> None:
    if sys.platform != "darwin":
        raise NotImplementedError("chmod: follow_symlinks unavailable on this platform")
    _act_on("chmod", path, 29, mode)

# All that exist here are for this system.
class Path(PurePosixPath):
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
        return Path(expanduser("~"))

    @classmethod
    def from_uri(cls, uri: str) -> Path:
        path = Path(_path_of(uri))
        if not path.is_absolute():
            raise ValueError(f"URI is not absolute: {uri!r}")
        return path

    def as_uri(self, _place: str = __place__) -> str:
        if not self.is_absolute():
            raise ValueError("relative paths can't be expressed as file URIs")
        _, root, tail = splitroot(self._text)
        return "file://" + root + quote(os.fsencode(tail))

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
        return False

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
        return getpwuid(os.stat(self._text, follow_symlinks=follow_symlinks).st_uid).pw_name

    def group(self, *, follow_symlinks: bool = True) -> str:
        return getgrgid(os.stat(self._text, follow_symlinks=follow_symlinks).st_gid).gr_name

    def absolute(self) -> Path:
        return self if self.is_absolute() else Path(os.getcwd(), self._text)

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
        if pattern.startswith("/"):
            raise NotImplementedError("Non-relative patterns are unsupported")
        parts = [part for part in pattern.split("/") if part and part != "."]
        if not parts:
            raise ValueError(f"Unacceptable pattern: {pattern!r}")
        if pattern.endswith("/"):
            parts.append("")
        start = "" if self._text == "." else join(self._text, "")
        return (Path(path) for path in _found(start, parts, False, recurse_symlinks, case_sensitive))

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
        if follow_symlinks:
            os.chmod(self._text, mode)
        else:
            _change_link(self._text, mode)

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
        is_link = not follow and self.info.is_symlink()
        if is_link:
            os.symlink(os.readlink(self._text), target._text)
        elif self.info.is_dir():
            names = os.listdir(self._text)
            os.mkdir(target._text)
            for name in names:
                (self / name)._copy(target / name, follow, preserve)
        else:
            _are_different(self, target)
            with open(self._text, "rb") as source, open(target._text, "wb") as file:
                copyfileobj(source, file)
        if preserve:
            self.info._give_to(target._text, not is_link)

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
            if not self.is_symlink() and self.is_dir():
                rmtree(self._text)
            else:
                self.unlink()
        return path

    def move_into(self, target_dir: StrPath) -> Path:
        return self.move(self._place_in(target_dir))

    def symlink_to(self, target: StrPath, target_is_directory: bool = False) -> None:
        os.symlink(target, self._text)

    def hardlink_to(self, target: StrPath) -> None:
        os.link(target, self._text)

def Path(path: PureWindowsPath, /, *args: StrPath) -> Path:
    return PosixPath(path.as_posix(), *args)

def Path(*args: StrPath) -> Path:
    return PosixPath(*args)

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
    try:
        is_same = source == target or samefile(source._text, target._text)
    except (OSError, ValueError):
        return
    if is_same:
        raise _CopyError("Source and target are the same file", source, target)

def _path_of(uri: str) -> str:
    scheme, authority, path, _, _ = urlsplit(uri)
    if scheme != "file":
        raise ValueError("URL is missing a 'file:' scheme")
    if authority not in ("", "localhost", os.uname().nodename):
        raise ValueError("file:// scheme is supported only on localhost")
    return os.fsdecode(unquote_to_bytes(path))

@final
class PosixPath(Path): pass

@final
class WindowsPath(Path):
    def __init__(self, *args: StrPath) -> None:
        raise UnsupportedOperation("cannot instantiate 'WindowsPath' on your system")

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

def _clean(path: str) -> str:
    if path and path[0] != "." and path[-1] != "/" and "//" not in path and "/." not in path:
        return path
    _, root, rest = splitroot(path)
    return root + "/".join([part for part in rest.split("/") if part and part != "."]) or "."

# Whether these parts of a path fit those of a pattern, where `**` is any number of them.
def _fits_all(parts: list[str], at: int, pattern: list[str], place: int) -> bool:
    if place == len(pattern):
        return at == len(parts)
    if pattern[place] != "**":
        is_it = at < len(parts) and _fits(parts[at], _pieces(pattern[place]))
        return is_it and _fits_all(parts, at + 1, pattern, place + 1)
    if place == len(pattern) - 1:
        return at < len(parts) or not parts
    if _fits_all(parts, at, pattern, place + 1):
        return True
    # The root alone is no part.
    first = at + (2 if at < len(parts) and not parts[at] else 1)
    return any([_fits_all(parts, end, pattern, place + 1) for end in range(first, len(parts))])

def _cased(text: str, is_exact: bool | None) -> str:
    return text.lower() if is_exact is False else text

# Everything that fits what is left of a pattern, in the order in which Python finds it.
def _found(path: str, parts: list[str], is_there: bool, follow: bool, is_exact: bool | None) -> Iterator[str]:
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
                is_it = len(pattern) == 1 or _fits_all(_cased(inside[start:], is_exact).split("/"), 0, pattern, 0)
                if parts:
                    inside += "/"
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
                pattern.append(_cased(rest[0], is_exact))
                rest = rest[1:]
            todo.append((path, rest, True, pattern, len(path)))
            if len(pattern) == 1:
                todo.append((path, rest, is_there, [], 0))
        elif (any([sign in parts[0] for sign in "*?["])
              or is_exact is not None and parts[0] not in ("", "..")):
            pieces, rest = _pieces(_cased(parts[0], is_exact)), parts[1:]
            for entry in _entries(path):
                inside = path + entry[1:]
                if _fits(_cased(entry[1:], is_exact), pieces) and (not rest or _is_folder(entry, inside, True)):
                    inner.append((inside + ("/" if rest else ""), rest, True, [], 0))
        else:
            part, rest = parts[0], parts[1:]
            todo.append((path + part + ("/" if rest else ""), rest, is_there and part in ("", ".."), [], 0))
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
