# Later: COPY_BUFSIZE ExecError ReadError RegistryError chown copyfileobj disk_usage get_archive_formats get_unpack_formats make_archive register_archive_format register_unpack_format unpack_archive unregister_archive_format unregister_unpack_format
# What a shell can do with files.
import os
import sys
from collections.abc import Callable
from fnmatch import fnmatch
from os.path import basename, exists, isdir, islink, join, realpath, samefile
from typing import StrPath
def OsChange(path: str, what: int, mode: int) -> None: ...
def OsCopy(source: str, target: str) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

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

def copytree[D](src: StrPath, dst: D, symlinks: bool = False, ignore: Callable[[str, list[str]], set[str]] | None = None,
                *, ignore_dangling_symlinks: bool = False, dirs_exist_ok: bool = False) -> D:
    _copy_tree(src, dst, symlinks, ignore, ignore_dangling_symlinks, dirs_exist_ok)
    return dst

def _copy_tree(src: str, dst: StrPath, symlinks: bool, ignore: Callable[[str, list[str]], set[str]] | None,
               ignore_dangling_symlinks: bool, dirs_exist_ok: bool) -> None:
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
                _copy_tree(entry.path, name, symlinks, ignore, ignore_dangling_symlinks, dirs_exist_ok)
            else:
                copy2(entry.path, name)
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

def rmtree[P](path: P, ignore_errors: bool = False) -> None:
    try:
        _remove_tree(path, ignore_errors)
    except FileNotFoundError:
        raise FileNotFoundError(f"[Errno 2] No such file or directory: {path!r}") from None
    except NotADirectoryError:
        raise NotADirectoryError(f"[Errno 20] Not a directory: {path!r}") from None

def _remove_tree(path: StrPath, ignore_errors: bool) -> None:
    try:
        if islink(path):
            raise OSError("Cannot call rmtree on a symbolic link")
        folders = [path]
        for folder in folders:
            try:
                entries = list(os.scandir(folder))
            except OSError:
                if not ignore_errors:
                    raise
                continue
            for entry in entries:
                if entry.is_dir(follow_symlinks=False):
                    folders.append(entry.path)
                else:
                    _remove(entry.path, 4, ignore_errors)
        for folder in reversed(folders):
            _remove(folder, 2, ignore_errors)
    except OSError:
        if not ignore_errors:
            raise

def _remove(path: str, what: int, ignore_errors: bool) -> None:
    try:
        OsChange(path, what, 0)
    except FileNotFoundError:
        pass
    except OSError:
        if not ignore_errors:
            raise

def move[D](src: StrPath, dst: D) -> D | str:
    if not isdir(dst):
        _move(src, dst, dst)
        return dst
    RefuseLater(not _is_same(src, dst) or islink(src), "moving a folder to where it is is not supported yet")
    path = join(dst, basename(src.rstrip("/")))
    if exists(path):
        raise Error(f"Destination path '{path}' already exists")
    _move(src, path, dst)
    return path

def _move(src: str, path: StrPath, dst: StrPath) -> None:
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
            copytree(src, path, True)
            rmtree(src)
        else:
            copy2(src, path)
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
