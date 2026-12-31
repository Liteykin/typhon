# What `shutil` does its own way on Unix.
from typing import Never
def OsChange(path: str, what: int, mode: int) -> None: ...
def SystemUser(what: int, name: str, number: int) -> str: ...

class _Failed:
    # Opening a folder isn't something that can be done again with only its path.
    @staticmethod
    def open(path: str) -> Never:
        raise TypeError("open() missing required argument 'flags' (pos 2)")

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

# The files that a command can mean.
def _commands(name: str, mode: int) -> list[str]:
    return [name]

def _looks_here(mode: int) -> bool:
    return False
