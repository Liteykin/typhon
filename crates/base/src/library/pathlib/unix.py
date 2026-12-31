
# What `pathlib` does its own way on Unix.
import sys
from grp import getgrgid
from os import _act_on
from pwd import getpwuid
from shutil import copyfileobj
from urllib.parse import unquote_to_bytes, urlsplit

_NAME = "PosixPath"

@final
class PosixPath(Path): pass

@final
class WindowsPath(Path):
    def __init__(self, *args: StrPath) -> None:
        raise UnsupportedOperation("cannot instantiate 'WindowsPath' on your system")

def _own(*args: StrPath) -> Path:
    return PosixPath(*args)

def _own_pure(*args: StrPath) -> PurePath:
    return PurePosixPath(*args)

def _uri_of(path: str) -> str:
    _, root, tail = posixpath.splitroot(path)
    return "file://" + root + quote(os.fsencode(tail))

def _path_of(uri: str) -> str:
    scheme, authority, path, _, _ = urlsplit(uri)
    if scheme != "file":
        raise ValueError("URL is missing a 'file:' scheme")
    if authority not in ("", "localhost", os.uname().nodename):
        raise ValueError("file:// scheme is supported only on localhost")
    return os.fsdecode(unquote_to_bytes(path))

def _owner_of(path: str, follow_symlinks: bool) -> str:
    return getpwuid(os.stat(path, follow_symlinks=follow_symlinks).st_uid).pw_name

def _group_of(path: str, follow_symlinks: bool) -> str:
    return getgrgid(os.stat(path, follow_symlinks=follow_symlinks).st_gid).gr_name

# Only some systems have permissions for a link itself.
def _set_mode(path: str, mode: int, follow_symlinks: bool) -> None:
    if follow_symlinks:
        os.chmod(path, mode)
    elif sys.platform == "darwin":
        _act_on("chmod", path, 29, mode)
    else:
        raise NotImplementedError("chmod: follow_symlinks unavailable on this platform")

# Gives a file the times and the permissions of another one.
def _give(target: str, details: os.stat_result, follow_symlinks: bool) -> None:
    os.utime(target, ns=(details.st_atime_ns, details.st_mtime_ns), follow_symlinks=follow_symlinks)
    if follow_symlinks or sys.platform == "darwin":
        _set_mode(target, details.st_mode & 0o7777, follow_symlinks)

def _copy_link(source: Path, target: Path) -> None:
    os.symlink(os.readlink(source._text), target._text)

def _copy_file(source: Path, target: Path, preserve_metadata: bool) -> None:
    _are_different(source, target)
    with open(source._text, "rb") as old, open(target._text, "wb") as new:
        copyfileobj(old, new)
    if preserve_metadata:
        source.info._give_to(target._text, True)
