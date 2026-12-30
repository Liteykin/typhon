# Later: ExecError register_archive_format register_unpack_format(extra_args) rmtree(onerror) rmtree(dir_fd) chown(dir_fd)
# What a shell can do with files.
import os
import sys
from collections.abc import Callable
from fnmatch import fnmatch
from io import Reader, Writer
from os.path import basename, exists, isdir, islink, join, realpath, samefile
from typing import NamedTuple, Never, Protocol, StrPath
from builtins.system import _failure
from builtins.archives import ReadError, RegistryError, make_archive, unpack_archive  # if named
from builtins.archives import get_archive_formats, unregister_archive_format  # if named
from builtins.archives import get_unpack_formats, register_unpack_format, unregister_unpack_format  # if named
def OsChange(path: str, what: int, mode: int) -> None: ...
def OsCopy(source: str, target: str) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def SystemUser(what: int, name: str, number: int) -> str: ...

COPY_BUFSIZE = 262144

class Error(OSError): pass
class SameFileError(Error): pass
class SpecialFileError(OSError): pass

class _TreeError(Error):
    def __init__(self, errors: list[tuple[str, str, str]]) -> None:
        super().__init__(errors)
        self.errors = errors

def _is_same(src: StrPath, dst: StrPath) -> bool:
    try:
        return samefile(src, dst)
    except OSError:
        return False

def _copy(src: StrPath, dst: StrPath, shown: str, follow: bool) -> None:
    if _is_same(src, dst):
        raise SameFileError(shown + " are the same file")
    for path in (src, dst):
        try:
            kind = os.stat(path).st_mode & 0o170000
        except OSError:
            continue
        if kind == 0o010000:
            raise SpecialFileError(f"`{path}` is a named pipe")
    if not follow and islink(src):
        os.symlink(os.readlink(src), dst)
        return
    try:
        OsCopy(src, dst)
    except IsADirectoryError as error:
        if exists(dst) or isdir(src):
            raise
        raise FileNotFoundError(f"Directory does not exist: {dst}") from error

def _copy_mode(src: StrPath, dst: StrPath, follow: bool) -> None:
    if follow or not islink(src) or not islink(dst):
        os.chmod(dst, os.stat(src).st_mode & 0o7777)

def _copy_details(src: StrPath, dst: StrPath, follow: bool) -> None:
    if follow or not islink(src) or not islink(dst):
        details = os.stat(src)
        os.utime(dst, ns=(details.st_atime_ns, details.st_mtime_ns))
        os.chmod(dst, details.st_mode & 0o7777)

# A file of the program's own often says nothing about how much it wrote.
class _Takes[T](Protocol):
    def write(self, data: T, /) -> None: ...

def copyfileobj(fsrc: Reader[bytes], fdst: Writer[bytes], length: int = 0) -> None:
    while data := fsrc.read(length or COPY_BUFSIZE):
        fdst.write(data)

def copyfileobj(fsrc: Reader[bytes], fdst: _Takes[bytes], length: int = 0) -> None:
    while data := fsrc.read(length or COPY_BUFSIZE):
        fdst.write(data)

def copyfileobj(fsrc: Reader[str], fdst: Writer[str], length: int = 0) -> None:
    while data := fsrc.read(length or COPY_BUFSIZE):
        fdst.write(data)

def copyfileobj(fsrc: Reader[str], fdst: _Takes[str], length: int = 0) -> None:
    while data := fsrc.read(length or COPY_BUFSIZE):
        fdst.write(data)

def copyfile[S, D](src: S, dst: D, *, follow_symlinks: bool = True) -> D:
    _copy(src, dst, f"{src!r} and {dst!r}", follow_symlinks)
    return dst

def copymode(src: StrPath, dst: StrPath, *, follow_symlinks: bool = True) -> None:
    _copy_mode(src, dst, follow_symlinks)

def copystat(src: StrPath, dst: StrPath, *, follow_symlinks: bool = True) -> None:
    _copy_details(src, dst, follow_symlinks)

def copy[S, D](src: S, dst: D, *, follow_symlinks: bool = True) -> D | str:
    if isdir(dst):
        path = join(dst, basename(src))
        _copy(src, path, f"{src!r} and {path!r}", follow_symlinks)
        _copy_mode(src, path, follow_symlinks)
        return path
    _copy(src, dst, f"{src!r} and {dst!r}", follow_symlinks)
    _copy_mode(src, dst, follow_symlinks)
    return dst

def copy2[S, D](src: S, dst: D, *, follow_symlinks: bool = True) -> D | str:
    if isdir(dst):
        path = join(dst, basename(src))
        _copy(src, path, f"{src!r} and {path!r}", follow_symlinks)
        _copy_details(src, path, follow_symlinks)
        return path
    _copy(src, dst, f"{src!r} and {dst!r}", follow_symlinks)
    _copy_details(src, dst, follow_symlinks)
    return dst

def ignore_patterns(*patterns: str) -> Callable[[str, list[str]], set[str]]:
    return lambda path, names: {name for name in names if any([fnmatch(name, pattern) for pattern in patterns])}

def copytree[D](
    src: StrPath, dst: D, symlinks: bool = False, ignore: Callable[[str, list[str]], set[str]] | None = None,
    copy_function: Callable[[str, str], object] = copy2, ignore_dangling_symlinks: bool = False, dirs_exist_ok: bool = False,
) -> D:
    _copy_tree(src, dst, symlinks, ignore, copy_function, ignore_dangling_symlinks, dirs_exist_ok)
    return dst

def _copy_tree(src: str, dst: StrPath, symlinks: bool, ignore: Callable[[str, list[str]], set[str]] | None,
               copy_function: Callable[[str, str], object], ignore_dangling_symlinks: bool, dirs_exist_ok: bool) -> None:
    entries = list(os.scandir(src))
    ignored: set[str] = set() if ignore is None else ignore(src, [entry.name for entry in entries])
    os.makedirs(dst, exist_ok=dirs_exist_ok)
    errors: list[tuple[str, str, str]] = []
    for entry in entries:
        if entry.name in ignored:
            continue
        name = join(dst, entry.name)
        try:
            if entry.is_symlink():
                target = os.readlink(entry.path)
                if symlinks:
                    os.symlink(target, name)
                    continue
                if ignore_dangling_symlinks and not exists(target):
                    continue
            if entry.is_dir():
                _copy_tree(entry.path, name, symlinks, ignore, copy_function, ignore_dangling_symlinks, dirs_exist_ok)
            else:
                copy_function(entry.path, name)
        except _TreeError as error:
            errors += error.errors
        except OSError as error:
            errors.append((entry.path, name, str(error)))
    try:
        _copy_details(src, dst, True)
    except OSError as error:
        errors.append((src, os.fspath(dst), str(error)))
    if errors:
        raise _TreeError(errors)

# What a program wants to do about a problem: it gets the function that failed, its path and the error.
type _OnTreeError = Callable[[Callable[[str], object], str, BaseException], object]

class _Failed:
    # Opening a folder isn't something that can be done again with only its path.
    @staticmethod
    def open(path: str) -> Never:
        raise TypeError("open() missing required argument 'flags' (pos 2)")

def rmtree[P](path: P, ignore_errors: bool = False) -> None:
    _remove_tree(path, repr(path), None, ignore_errors)

def rmtree(path: str, ignore_errors: bool = False, *, onexc: _OnTreeError | None) -> None:
    _remove_tree(path, repr(path), onexc, ignore_errors)

def _remove_tree(top: StrPath, shown: str, onexc: _OnTreeError | None, ignore_errors: bool) -> None:
    def fail(function: Callable[[str], object], path: str, error: OSError, name: str | None = None) -> None:
        if ignore_errors:
            return
        about = name if name is not None else shown if path == top else repr(path)
        error = _failure(error.errno or 0, about) if error.errno else OSError(f"[Errno None] None: {about}")
        if onexc is None:
            raise error from None
        onexc(function, path, error)

    try:
        if islink(top) and exists(top):
            fail(islink, top, OSError())
            return
        os.lstat(top)
    except OSError as error:
        fail(os.lstat, top, error)
        return
    # Folders, and whether what is in them is still there.
    left = [(top, True)]
    while left:
        path, is_full = left.pop()
        if not is_full:
            try:
                OsChange(path, 2, 0)
            except OSError as error:
                if path == top or error.errno != 2:
                    fail(os.rmdir, path, error)
            continue
        try:
            entries = list(os.scandir(path))
        except OSError as error:
            if error.errno == 20:
                left.append((path, False))
                fail(os.scandir, path, error)
            elif path == top or error.errno != 2:
                fail(_Failed.open, path, error)
            continue
        left.append((path, False))
        for entry in entries:
            if entry.is_dir(follow_symlinks=False):
                left.append((entry.path, True))
                continue
            try:
                OsChange(entry.path, 4, 0)
            except FileNotFoundError:
                pass
            except OSError as error:
                # What this raises is a problem of the folder too.
                try:
                    fail(os.unlink, entry.path, error, repr(entry.name))
                except OSError as again:
                    if path == top or again.errno != 2:
                        fail(os.scandir, path, again)
                    break

def move[D](src: StrPath, dst: D, copy_function: Callable[[str, str], object] = copy2) -> D | str:
    if not isdir(dst):
        _move(src, dst, dst, copy_function)
        return dst
    RefuseLater(not _is_same(src, dst) or islink(src), "moving a folder to where it is is not supported yet")
    path = join(dst, basename(src.rstrip("/")))
    if exists(path):
        raise Error(f"Destination path '{path}' already exists")
    _move(src, path, dst, copy_function)
    return path

def _move(src: str, path: StrPath, dst: StrPath, copy_function: Callable[[str, str], object]) -> None:
    try:
        os.rename(src, path)
    except OSError:
        if islink(src):
            os.symlink(os.readlink(src), path)
            os.unlink(src)
        elif isdir(src):
            if (realpath(dst).rstrip("/") + "/").startswith(realpath(src).rstrip("/") + "/"):
                raise Error(f"Cannot move a directory '{src}' into itself '{dst}'.")
            if sys.platform == "darwin" and not os.access(src, os.W_OK) and os.listdir(src):
                raise PermissionError(f"Cannot move the non-empty directory '{src}': "
                                      f"Lacking write permission to '{src}'.")
            copytree(src, path, True, copy_function=copy_function)
            rmtree(src)
        else:
            copy_function(src, path)
            os.unlink(src)

def which(cmd: StrPath, mode: int = 1, path: StrPath | None = None) -> str | None:
    folder, name = os.path.split(cmd)
    if folder:
        folders = [folder]
    else:
        if path is None:
            path = os.environ.get("PATH", "/usr/bin:/bin:/usr/sbin:/sbin" if sys.platform == "darwin" else "/bin:/usr/bin")
        folders = path.split(":") if path else []
    for folder in folders:
        file = join(folder, name)
        if exists(file) and os.access(file, mode) and not isdir(file):
            return file
    return None

class _ntuple_diskusage(NamedTuple):
    total: int
    used: int
    free: int

    def __repr__(self) -> str:
        return f"usage(total={self.total}, used={self.used}, free={self.free})"

def disk_usage(path: StrPath) -> _ntuple_diskusage:
    disk = os.statvfs(path)
    size = disk.f_frsize
    return _ntuple_diskusage(disk.f_blocks * size, (disk.f_blocks - disk.f_bfree) * size, disk.f_bavail * size)

# The number of a user or a group, which `what` tells apart.
def _number_of(owner: str | int | None, what: int, kind: str) -> int:
    if owner is None:
        return -1
    if isinstance(owner, int):
        return owner
    found = SystemUser(what, owner, 0)
    if not found:
        raise LookupError(f"no such {kind}: {owner!r}")
    return int(found.split("\0")[2])

def chown(path: StrPath, user: str | int | None = None, group: str | int | None = None, *, follow_symlinks: bool = True) -> None:
    if user is None and group is None:
        raise ValueError("user and/or group must be set")
    os.chown(path, _number_of(user, 0, "user"), _number_of(group, 3, "group"), follow_symlinks=follow_symlinks)

def _size_in(name: str) -> int:
    try:
        return int(os.environ[name])
    except (KeyError, ValueError):
        return 0

def get_terminal_size(fallback: tuple[int, int] = (80, 24)) -> os.terminal_size:
    columns = _size_in("COLUMNS")
    lines = _size_in("LINES")
    if columns <= 0 or lines <= 0:
        try:
            size = os.get_terminal_size(1)
        except OSError:
            size = os.terminal_size(fallback[0], fallback[1])
        if columns <= 0:
            columns = size.columns or fallback[0]
        if lines <= 0:
            lines = size.lines or fallback[1]
    return os.terminal_size(columns, lines)
