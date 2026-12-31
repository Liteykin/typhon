
# What `pathlib` does its own way on Windows.
from os import OsMove
from platform import node
from urllib.parse import unquote_to_bytes, urlsplit

_NAME = "WindowsPath"

@final
class WindowsPath(Path): pass

@final
class PosixPath(Path):
    def __init__(self, *args: StrPath) -> None:
        raise UnsupportedOperation("cannot instantiate 'PosixPath' on your system")

def _own(*args: StrPath) -> Path:
    return WindowsPath(*args)

def _own_pure(*args: StrPath) -> PurePath:
    return PureWindowsPath(*args)

def _uri_of(path: str) -> str:
    drive, root, tail = ntpath.splitroot(path.replace("\\", "/"))
    if drive.startswith("//?/"):
        drive = drive[4:]
        if drive[:4].upper() == "UNC/":
            drive = "//" + drive[4:]
    if drive[1:] == ":":
        drive = "///" + drive
    return "file:" + quote(os.fsencode(drive), "/:") + root + quote(os.fsencode(tail))

def _path_of(uri: str) -> str:
    scheme, authority, path, _, _ = urlsplit(uri)
    if scheme != "file":
        raise ValueError("URL is missing a 'file:' scheme")
    if authority[1:2] == ":":
        path = authority + path
    elif authority not in ("", "localhost", node()):
        path = "//" + authority + path
    elif path.startswith("///"):
        path = path[1:]
    else:
        # A slash before a drive isn't a part of it, and old addresses have a `|` after the letter.
        if path[:1] == "/" and path[2:3] in (":", "|"):
            path = path[1:]
        if path[1:2] == "|":
            path = path[:1] + ":" + path[2:]
    return os.fsdecode(unquote_to_bytes(path.replace("/", "\\")))

def _owner_of(path: str, follow_symlinks: bool) -> str:
    raise UnsupportedOperation("WindowsPath.owner() is unsupported on this system")

def _group_of(path: str, follow_symlinks: bool) -> str:
    raise UnsupportedOperation("WindowsPath.group() is unsupported on this system")

# The system changes a link itself, so this looks for what it leads to.
def _set_mode(path: str, mode: int, follow_symlinks: bool) -> None:
    if follow_symlinks and islink(path):
        # If there is nothing, the failure names the link.
        os.stat(path)
        path = realpath(path)
    os.chmod(path, mode)

# Gives a file the times and the permissions of another one. Python can't change the times of a
# link itself.
def _give(target: str, details: os.stat_result, follow_symlinks: bool) -> None:
    if follow_symlinks:
        os.utime(target, ns=(details.st_atime_ns, details.st_mtime_ns))
    _set_mode(target, details.st_mode & 0o7777, follow_symlinks)

def _copy_link(source: Path, target: Path) -> None:
    os.symlink(os.readlink(source._text), target._text, source.info.is_dir())

# The system gives the new file the time of the last change and the attributes in any case.
def _copy_file(source: Path, target: Path, preserve_metadata: bool) -> None:
    OsMove(source._text, target._text, 5)
