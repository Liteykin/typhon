# Later: PathLike execle execlpe spawnle spawnlpe fwalk(dir_fd) sendfile(headers) sendfile(trailers) sendfile(flags) posix_spawn(setsigmask) posix_spawn(setsigdef) posix_spawn(scheduler) statvfs_result.f_fsid access(dir_fd) access(effective_ids) access(follow_symlinks) chown(dir_fd) lstat(dir_fd) makedirs(parent_mode) mkdir(dir_fd) mkfifo(dir_fd) mknod(dir_fd) open(dir_fd) posix_spawnp(scheduler) posix_spawnp(setsigdef) posix_spawnp(setsigmask) readlink(dir_fd) remove(dir_fd) rename(dst_dir_fd) rename(src_dir_fd) replace(dst_dir_fd) replace(src_dir_fd) rmdir(dir_fd) stat(dir_fd) symlink(dir_fd) unlink(dir_fd)
from builtins.system import _call, _exit_code, _failure, _goes_on, _pipe, _read_part, _wake, _write_part
from io import BufferedRandom, BufferedReader, BufferedWriter, TextIOWrapper, open as _open
from os.path import _environ, _said
from os.path import _environment
from os.path import _seconds
from os.path import join, split
from os.path import exists, isdir, isfile, islink
from resource import _rusage, struct_rusage
from typing import Callable, Iterable, Iterator, Literal, Mapping, NamedTuple, Never, Sequence, StrPath
def OsChange(path: str, what: int, mode: int) -> None: ...
def OsAccess(path: str, mode: int) -> bool: ...
def OsHere() -> str: ...
def OsRandom() -> int: ...
def OsLink(path: str) -> str: ...
def OsMove(source: str, target: str, what: int) -> None: ...
def OsNames(path: str, kinds: int) -> str: ...
def OsOwner(path: str, user: int, group: int, follows: int) -> None: ...
def OsProcess() -> int: ...
def OsProcessors() -> int: ...
def OsStat(path: str, follows: int) -> str: ...
def OsStatOpen(file: int) -> str: ...
def OsTimes(path: str, read: int, changed: int, follows: int) -> None: ...
def OsTerminal(file: int) -> int: ...
def LastFailure() -> int: ...
def SystemCall(what: int, first: int, second: int) -> int: ...
def SystemOpen(path: str, flags: int, mode: int) -> int: ...
def SysPlatform() -> str: ...
def ProcessLeave(code: int) -> None: ...
def ProcessStart(paths: str, arguments: str, folder: str, environment: str, numbers: str) -> int: ...
def ProcessReplace(paths: str, arguments: str, environment: str) -> int: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def SystemAct(what: int, text: str, data: bytes, a: int, b: int, c: int, d: int) -> int: ...
def SystemAsk(what: int, text: str, a: int, b: int, c: int) -> bytes: ...
def SystemControl(is_device: int, file: int, what: int, argument: int) -> int: ...
def SystemSeek(file: int, offset: int, whence: int) -> int: ...
def SystemText(what: int, number: int) -> str: ...

name = "posix"
linesep = "\n"
curdir = "."
pardir = ".."
extsep = "."
sep = "/"
pathsep = ":"
altsep: str | None = None
defpath = "/bin:/usr/bin"
devnull = "/dev/null"
F_OK = 0
R_OK = 4
W_OK = 2
X_OK = 1
SEEK_SET = 0
SEEK_CUR = 1
SEEK_END = 2
environ: dict[str, str] = _environ
error = OSError
_is_mac = SysPlatform() == "darwin"
O_RDONLY = 0
O_WRONLY = 1
O_RDWR = 2
O_APPEND = 0x8 if _is_mac else 0o2000
O_CREAT = 0x200 if _is_mac else 0o100
O_TRUNC = 0x400 if _is_mac else 0o1000
O_EXCL = 0x800 if _is_mac else 0o200
O_NONBLOCK = 0x4 if _is_mac else 0o4000
O_CLOEXEC = 0x1000000 if _is_mac else 0o2000000
O_NOCTTY = 0x20000 if _is_mac else 0o400
EX_OK = 0
EX_USAGE = 64
EX_DATAERR = 65
EX_NOINPUT = 66
EX_NOUSER = 67
EX_NOHOST = 68
EX_UNAVAILABLE = 69
EX_SOFTWARE = 70
EX_OSERR = 71
EX_OSFILE = 72
EX_CANTCREAT = 73
EX_IOERR = 74
EX_TEMPFAIL = 75
EX_PROTOCOL = 76
EX_NOPERM = 77
EX_CONFIG = 78
WNOHANG = 1
WUNTRACED = 2
WEXITED = 4
P_ALL = 0
P_PID = 1
P_PGID = 2
P_WAIT = 0
P_NOWAIT = 1
P_NOWAITO = 1
CLD_EXITED = 1
CLD_KILLED = 2
CLD_DUMPED = 3
CLD_TRAPPED = 4
CLD_STOPPED = 5
CLD_CONTINUED = 6
F_ULOCK = 0
F_LOCK = 1
F_TLOCK = 2
F_TEST = 3
NODEV = -1
O_ACCMODE = 3
POSIX_SPAWN_OPEN = 0
POSIX_SPAWN_CLOSE = 1
POSIX_SPAWN_DUP2 = 2
PRIO_PROCESS = 0
PRIO_PGRP = 1
PRIO_USER = 2
ST_RDONLY = 1
ST_NOSUID = 2
supports_bytes_environ = True

def getenv(key: str, default: str) -> str:
    return environ.get(key, default)

def getenv(key: str, default: str | None = None) -> str | None:
    return environ[key] if key in environ else default

def getcwd() -> str:
    return OsHere()

def getpid() -> int:
    return OsProcess()

def cpu_count() -> int | None:
    return OsProcessors()

class terminal_size(NamedTuple):
    columns: int
    lines: int

    def __repr__(self) -> str:
        return f"os.terminal_size(columns={self.columns}, lines={self.lines})"

def get_terminal_size(fd: int = 1, /) -> terminal_size:
    size = OsTerminal(fd)
    return terminal_size(size % 65536, size // 65536)

def chdir(path: StrPath) -> None:
    OsChange(path, 0, 0)

def mkdir(path: StrPath, mode: int = 0o777) -> None:
    OsChange(path, 1, mode)

def rmdir(path: StrPath) -> None:
    OsChange(path, 2, 0)

def remove(path: StrPath) -> None:
    OsChange(path, 3, 0)

def unlink(path: StrPath) -> None:
    OsChange(path, 4, 0)

def rename(src: StrPath, dst: StrPath) -> None:
    OsMove(src, dst, 0)

def replace(src: StrPath, dst: StrPath) -> None:
    OsMove(src, dst, 1)

def listdir(path: StrPath | None = None) -> list[str]:
    names = OsNames("." if path is None else path, 0)
    return names.split("\0") if names else []

def symlink(src: StrPath, dst: StrPath, target_is_directory: bool = False) -> None:
    OsMove(src, dst, 2)

def link(src: StrPath, dst: StrPath) -> None:
    OsMove(src, dst, 3)

def readlink(path: StrPath) -> str:
    return OsLink(path)

def access(path: StrPath, mode: int) -> bool:
    return OsAccess(path, mode)

def chmod(path: StrPath, mode: int) -> None:
    OsChange(path, 8, mode)

def chown(path: StrPath, uid: int, gid: int, *, follow_symlinks: bool = True) -> None:
    OsOwner(path, _owner(uid, "uid"), _owner(gid, "gid"), int(follow_symlinks))

def lchown(path: StrPath, uid: int, gid: int) -> None:
    OsOwner(path, _owner(uid, "uid"), _owner(gid, "gid"), 0)

def _owner(number: int, what: str) -> int:
    if number >= 1 << 63:
        raise OverflowError(f"{what} is greater than maximum")
    if not -1 <= number <= 0xFFFFFFFF:
        raise OverflowError(f"{what} is less than minimum")
    return number

def mkfifo(path: StrPath, mode: int = 0o666) -> None:
    OsChange(path, 9, mode)

def utime(path: StrPath, times: tuple[float, float] | None = None, *, ns: tuple[int, int] | None = None,
          follow_symlinks: bool = True) -> None:
    if times is not None and ns is not None:
        raise ValueError("utime: you may specify either 'times' or 'ns' but not both")
    if times is not None:
        OsTimes(path, _nanoseconds(times[0]), _nanoseconds(times[1]), int(follow_symlinks))
    elif ns is not None:
        OsTimes(path, ns[0], ns[1], int(follow_symlinks))
    else:
        OsChange(path, 5, int(not follow_symlinks))

def _nanoseconds(seconds: float) -> int:
    whole = int(seconds)
    return whole * 1_000_000_000 + int((seconds - whole) * 1e9 // 1)

def fspath(path: StrPath) -> str:
    return path

class stat_result:
    def __init__(self, numbers: str) -> None:
        all = [int(number) for number in numbers.split(" ")]
        self.st_mode, self.st_ino, self.st_dev, self.st_nlink, self.st_uid, self.st_gid, self.st_size = all[:7]
        self.st_atime_ns, self.st_mtime_ns, self.st_ctime_ns = all[7:]

    @property
    def st_atime(self) -> float:
        return _seconds(self.st_atime_ns)

    @property
    def st_mtime(self) -> float:
        return _seconds(self.st_mtime_ns)

    @property
    def st_ctime(self) -> float:
        return _seconds(self.st_ctime_ns)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, stat_result) and self._numbers() == other._numbers()

    # What a tuple of these has in CPython, with times in whole seconds.
    def _numbers(self) -> list[int]:
        times = [self.st_atime_ns // 10**9, self.st_mtime_ns // 10**9, self.st_ctime_ns // 10**9]
        return [self.st_mode, self.st_ino, self.st_dev, self.st_nlink, self.st_uid, self.st_gid, self.st_size, *times]

    def __repr__(self) -> str:
        return (f"os.stat_result(st_mode={self.st_mode}, st_ino={self.st_ino}, st_dev={self.st_dev}, "
                f"st_nlink={self.st_nlink}, st_uid={self.st_uid}, st_gid={self.st_gid}, st_size={self.st_size}, "
                f"st_atime={self.st_atime_ns // 10**9}, st_mtime={self.st_mtime_ns // 10**9}, "
                f"st_ctime={self.st_ctime_ns // 10**9})")

def stat(path: StrPath, *, follow_symlinks: bool = True) -> stat_result:
    return stat_result(OsStat(path, int(follow_symlinks)))

def lstat(path: StrPath) -> stat_result:
    return stat_result(OsStat(path, 0))

def fstat(fd: int) -> stat_result:
    return stat_result(OsStatOpen(fd))

class DirEntry:
    __module__ = "posix"

    def __init__(self, folder: str, entry: str) -> None:
        self.name = entry[1:]
        self.path = join(folder, entry[1:])
        self._kind = entry[0]

    def __repr__(self) -> str:
        return f"<DirEntry {self.name!r}>"

    def __fspath__(self) -> str:
        return self.path

    def is_symlink(self) -> bool:
        return self._kind == "l" or self._kind == "?" and islink(self.path)

    def is_dir(self, *, follow_symlinks: bool = True) -> bool:
        if self._kind in "df":
            return self._kind == "d"
        return isdir(self.path) and (follow_symlinks or not islink(self.path))

    def is_file(self, *, follow_symlinks: bool = True) -> bool:
        return self._kind != "d" and isfile(self.path) and (follow_symlinks or not self.is_symlink())

    def stat(self, *, follow_symlinks: bool = True) -> stat_result:
        return stat_result(OsStat(self.path, int(follow_symlinks)))

    def inode(self) -> int:
        return stat_result(OsStat(self.path, 0)).st_ino

class _Entries:
    __module__ = "posix"

    def __init__(self, folder: str) -> None:
        names = OsNames(folder, 1)
        self._folder = folder
        self._names = names.split("\0")[::-1] if names else []

    def __iter__(self) -> _Entries:
        return self

    def __next__(self) -> DirEntry:
        if not self._names:
            raise StopIteration
        return DirEntry(self._folder, self._names.pop())

    def __enter__(self) -> _Entries:
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    def close(self) -> None:
        self._names = []

def scandir(path: StrPath | None = None) -> _Entries:
    return _Entries("." if path is None else path)

def makedirs(name: StrPath, mode: int = 0o777, exist_ok: bool = False) -> None:
    head, tail = split(name)
    if not tail:
        head, tail = split(head)
    if head and tail and not exists(head):
        try:
            makedirs(head, exist_ok=exist_ok)
        except FileExistsError:
            pass
        if tail == ".":
            return
    try:
        mkdir(name, mode)
    except OSError:
        if not exist_ok or not isdir(name):
            raise

def removedirs(name: StrPath) -> None:
    rmdir(name)
    head, tail = split(name)
    if not tail:
        head, tail = split(head)
    while head and tail:
        try:
            rmdir(head)
        except OSError:
            break
        head, tail = split(head)

def walk(
    top: StrPath, topdown: bool = True, onerror: Callable[[OSError], None] | None = None, followlinks: bool = False,
) -> Iterator[tuple[str, list[str], list[str]]]:
    return _walk(top, topdown, followlinks, True, onerror)

# Everything below a folder, where a link to another one is one, or else a file.
def _walk(
    top: str, topdown: bool, followlinks: bool, is_folder: bool, onerror: Callable[[OSError], None] | None = None,
) -> Iterator[tuple[str, list[str], list[str]]]:
    stack: list[str | tuple[str, list[str], list[str]]] = [top]
    while stack:
        here = stack.pop()
        if not isinstance(here, str):
            yield here
            continue
        folders: list[str] = []
        files: list[str] = []
        inside: list[str] = []
        try:
            for entry in scandir(here):
                if not entry.is_dir(follow_symlinks=is_folder):
                    files.append(entry.name)
                    continue
                folders.append(entry.name)
                if not topdown and (followlinks or not entry.is_symlink()):
                    inside.append(entry.path)
        except OSError as error:
            if onerror is not None:
                onerror(error)
            continue
        if topdown:
            yield here, folders, files
            # Whoever goes over them may have changed the list.
            for name in folders:
                path = join(here, name)
                if followlinks or not islink(path):
                    inside.append(path)
        else:
            stack.append((here, folders, files))
        stack += reversed(inside)

def urandom(size: int, /) -> bytes:
    if size < 0:
        raise ValueError("negative argument not allowed")
    data = bytearray(size)
    for place in range(size):
        data[place] = OsRandom() & 255
    return bytes(data)

def open(path: StrPath, flags: int, mode: int = 0o777) -> int:
    if "\0" in path:
        raise ValueError("open: embedded null character in path")
    while (file := SystemOpen(path, flags, mode)) < 0:
        if not _goes_on():
            raise _failure(LastFailure(), repr(path))
    return file

def fdopen(fd: int, mode: Literal["rb", "br"], buffering: int = -1) -> BufferedReader:
    return _open(fd, mode, buffering)

def fdopen(fd: int, mode: Literal["wb", "bw", "ab", "ba", "xb", "bx"], buffering: int = -1) -> BufferedWriter:
    return _open(fd, mode, buffering)

def fdopen(fd: int, mode: Literal["rb+", "r+b", "wb+", "w+b", "ab+", "a+b", "xb+", "x+b"], buffering: int = -1) -> BufferedRandom:
    return _open(fd, mode, buffering)

def fdopen(
    fd: int,
    mode: str = "r",
    buffering: int = -1,
    encoding: str | None = None,
    errors: str | None = None,
    newline: str | None = None,
) -> TextIOWrapper:
    return _open(fd, mode, buffering, encoding, errors, newline)

def fsencode(filename: StrPath) -> bytes:
    return filename.encode()

def fsencode(filename: bytes) -> bytes:
    return filename

def fsdecode(filename: StrPath) -> str:
    return filename

def fsdecode(filename: bytes) -> str:
    return filename.decode()

def close(fd: int) -> None:
    _call(0, fd)

def closerange(fd_low: int, fd_high: int, /) -> None:
    for file in range(fd_low, fd_high):
        try:
            _call(0, file)
        except OSError:
            pass

def read(fd: int, length: int, /) -> bytes:
    if length < 0:
        raise _failure(22)
    return _read_part(fd, length)

def write[B: (bytes, bytearray)](fd: int, data: B, /) -> int:
    return _write_part(fd, bytes(data))

def lseek(fd: int, position: int, whence: int, /) -> int:
    place = SystemSeek(fd, position, whence)
    if place < 0:
        raise _failure(LastFailure())
    return place

def pipe() -> tuple[int, int]:
    return _pipe()

def pipe2(flags: int, /) -> tuple[int, int]:
    if flags & ~(O_NONBLOCK | O_CLOEXEC):
        raise _failure(22)
    files = _pipe()
    for file in files:
        set_inheritable(file, flags & O_CLOEXEC == 0)
        if flags & O_NONBLOCK:
            set_blocking(file, False)
    return files

def dup(fd: int, /) -> int:
    return _call(1, fd)

def dup2(fd: int, fd2: int, inheritable: bool = True) -> int:
    file = _call(2, fd, fd2)
    if not inheritable:
        _call(24, fd2, 1)
    return file

def get_inheritable(fd: int, /) -> bool:
    return _call(20, fd, 1) % 2 == 0

def set_inheritable(fd: int, inheritable: int, /) -> None:
    _call(24, fd, int(not inheritable))

def isatty(fd: int, /) -> bool:
    try:
        return _call(19, fd) != 0
    except OSError:
        return False

def fsync(fd: int) -> None:
    _call(16, fd)

def ftruncate(fd: int, length: int, /) -> None:
    _call(17, fd, length)

def truncate(path: StrPath, length: int) -> None:
    file = open(path, O_WRONLY)
    try:
        _call(17, file, length)
    finally:
        close(file)

def ttyname(fd: int, /) -> str:
    name = SystemText(3, fd)
    if not name:
        raise _failure(LastFailure())
    return name

def posix_openpt(oflag: int, /) -> int:
    return _call(32, oflag)

def grantpt(fd: int, /) -> None:
    _call(33, fd)

def unlockpt(fd: int, /) -> None:
    _call(34, fd)

def ptsname(fd: int, /) -> str:
    name = SystemText(5, fd)
    if not name:
        raise _failure(LastFailure())
    return name

def openpty() -> tuple[int, int]:
    master = posix_openpt(O_RDWR | O_NOCTTY)
    set_inheritable(master, False)
    grantpt(master)
    unlockpt(master)
    return master, open(ptsname(master), O_RDWR | O_NOCTTY)

def renames(old: StrPath, new: StrPath) -> None:
    head, tail = split(new)
    if head and tail and not exists(head):
        makedirs(head)
    rename(old, new)
    head, tail = split(old)
    if head and tail:
        try:
            removedirs(head)
        except OSError:
            pass

def getppid() -> int:
    return _call(11)

def getuid() -> int:
    return _call(7)

def geteuid() -> int:
    return _call(8)

def getgid() -> int:
    return _call(9)

def getegid() -> int:
    return _call(10)

def getpgid(pid: int) -> int:
    return _call(12, pid)

def getpgrp() -> int:
    return _call(12)

def getsid(pid: int, /) -> int:
    return _call(13, pid)

def setsid() -> None:
    _call(14)

def setpgid(pid: int, pgrp: int, /) -> None:
    _call(21, pid, pgrp)

def umask(mask: int, /) -> int:
    return _call(15, mask)

def kill(pid: int, signal: int, /) -> None:
    _call(4, pid, signal)
    _wake()

def killpg(pgid: int, signal: int, /) -> None:
    _call(5, pgid, signal)
    _wake()

def waitpid(pid: int, options: int, /) -> tuple[int, int]:
    found = _call(6, pid, options)
    return found // 4294967296, found % 4294967296

def wait() -> tuple[int, int]:
    return waitpid(-1, 0)

def waitstatus_to_exitcode(status: int) -> int:
    if status % 256 == 127:
        raise ValueError(f"process stopped by delivery of signal {status // 256 % 256}")
    return _exit_code(status)

def WIFEXITED(status: int) -> bool:
    return status % 128 == 0

def WEXITSTATUS(status: int) -> int:
    return status // 256 % 256

def WIFSIGNALED(status: int) -> bool:
    return 0 < status % 128 < 127

def WTERMSIG(status: int) -> int:
    return status % 128

def strerror(code: int, /) -> str:
    return SystemText(0, code)

def getlogin() -> str:
    name = SystemText(2, 0)
    if not name:
        raise _failure(LastFailure())
    return name

class uname_result(NamedTuple):
    __module__ = "posix"

    sysname: str
    nodename: str
    release: str
    version: str
    machine: str

    def __repr__(self) -> str:
        return (
            f"posix.uname_result(sysname={self.sysname!r}, nodename={self.nodename!r}, release={self.release!r}, "
            f"version={self.version!r}, machine={self.machine!r})"
        )

def uname() -> uname_result:
    sysname, nodename, release, version, machine = SystemText(4, 0).split("\0")
    return uname_result(sysname, nodename, release, version, machine)

def get_exec_path(env: dict[str, str] | None = None) -> list[str]:
    return (environ if env is None else env).get("PATH", defpath).split(pathsep)

def nice(increment: int, /) -> int:
    # -1 is a priority like any other. Only a failure has a number.
    priority = SystemCall(18, increment, 0)
    if priority == -1 and LastFailure() != 0:
        raise _failure(LastFailure())
    return priority

# What `os.register_at_fork` gets: before it, then in this process, then in the new one.
_around_fork: tuple[list[Callable[[], None]], list[Callable[[], None]], list[Callable[[], None]]] = [], [], []

def register_at_fork(
    *, before: Callable[[], None] | None = None, after_in_child: Callable[[], None] | None = None,
    after_in_parent: Callable[[], None] | None = None,
) -> None:
    if before is None and after_in_child is None and after_in_parent is None:
        raise TypeError("At least one argument is required.")
    if before is not None:
        _around_fork[0].insert(0, before)
    if after_in_parent is not None:
        _around_fork[1].append(after_in_parent)
    if after_in_child is not None:
        _around_fork[2].append(after_in_child)

def _call_all(all: list[Callable[[], None]]) -> None:
    for function in all:
        try:
            function()
        except Exception:
            RefuseLater(False, "an exception in a function that `os.register_at_fork` got")

def fork() -> int:
    _call_all(_around_fork[0])
    process = _call(22)
    _call_all(_around_fork[2 if process == 0 else 1])
    return process

def _exit(status: int) -> Never:
    ProcessLeave(status)
    raise SystemExit

def abort() -> None:
    _call(4, getpid(), 6)

def system(command: str) -> int:
    process = ProcessStart("/bin/sh", f"sh\0-c\0{command}", "", _environment(), "-1 -1 -1 0 0 -1 -1 1")
    if process < 0:
        raise _failure(LastFailure())
    return waitpid(process, 0)[1]

# A call of the system that says with a number how it went.
def _act(what: int, a: int = 0, b: int = 0, c: int = 0, d: int = 0, *, path: str | None = None, data: bytes = b"") -> int:
    while (result := SystemAct(what, "" if path is None else path, data, a, b, c, d)) < 0 and LastFailure() != 0:
        if not _goes_on():
            raise _failure(LastFailure(), "" if path is None else repr(path))
    return result

# The same for the function with this name, which takes a path.
def _act_on(function: str, path: str, what: int, a: int = 0, b: int = 0) -> int:
    if "\0" in path:
        raise ValueError(f"{function}: embedded null character in path")
    return _act(what, a, b, path=path)

# The bytes of something that the system knows.
def _ask(what: int, a: int = 0, b: int = 0, c: int = 0, *, path: str | None = None) -> bytes:
    while not (found := SystemAsk(what, "" if path is None else path, a, b, c)) and LastFailure() != 0:
        if not _goes_on():
            raise _failure(LastFailure(), "" if path is None else repr(path))
    return found

def _name(name: str, what: str = "byte") -> str:
    if "\0" in name:
        raise ValueError(f"embedded null {what}")
    return name

def chroot(path: StrPath) -> None:
    _act_on("chroot", path, 0)

def fchdir(fd: int) -> None:
    _act(1, fd)

def fchmod(fd: int, mode: int) -> None:
    _act(2, fd, mode)

def fchown(fd: int, uid: int, gid: int) -> None:
    _act(3, fd, _owner(uid, "uid"), _owner(gid, "gid"))

def getpriority(which: int, who: int) -> int:
    return _act(4, which, who)

def setpriority(which: int, who: int, priority: int) -> None:
    _act(5, which, who, priority)

def lockf(fd: int, command: int, length: int, /) -> None:
    _act(6, fd, command, length)

def mknod(path: StrPath, mode: int = 0o600, device: int = 0) -> None:
    if "\0" in path:
        raise ValueError("mknod: embedded null character in path")
    while SystemAct(7, path, b"", mode, device, 0, 0) < 0:
        if not _goes_on():
            raise _failure(LastFailure())

# The number of something that has a name and one.
def _number(name: str | int, names: dict[str, int]) -> int:
    if isinstance(name, int):
        return name
    if name not in names:
        raise ValueError("unrecognized configuration name")
    return names[name]

def pathconf(path: StrPath, name: str | int) -> int:
    return _act_on("pathconf", path, 8, _number(name, pathconf_names))

def pathconf(path: int, name: str | int) -> int:
    return fpathconf(path, name)

def fpathconf(fd: int, name: str | int, /) -> int:
    return _act(9, fd, _number(name, pathconf_names))

def sysconf(name: str | int, /) -> int:
    return _act(10, _number(name, sysconf_names))

def confstr(name: str | int, /) -> str | None:
    return _ask(0, _number(name, confstr_names)).decode() or None

def setuid(uid: int, /) -> None:
    _act(11, _owner(uid, "uid"))

def setgid(gid: int, /) -> None:
    _act(12, _owner(gid, "gid"))

def seteuid(euid: int, /) -> None:
    _act(13, _owner(euid, "uid"))

def setegid(egid: int, /) -> None:
    _act(14, _owner(egid, "gid"))

def setreuid(ruid: int, euid: int, /) -> None:
    _act(15, _owner(ruid, "uid"), _owner(euid, "uid"))

def setregid(rgid: int, egid: int, /) -> None:
    _act(16, _owner(rgid, "gid"), _owner(egid, "gid"))

def _groups(data: bytes) -> list[int]:
    return [int.from_bytes(data[at:at + 4], "little") for at in range(0, len(data), 4)]

def getgroups() -> list[int]:
    return _groups(_ask(1))

def getgrouplist(user: str, group: int, /) -> list[int]:
    return _groups(_ask(2, _owner(group, "gid"), path=_name(user, "character")))

def setgroups(groups: Sequence[int], /) -> None:
    _act(26, data=b"".join([(_owner(group, "gid") & 0xFFFFFFFF).to_bytes(4, "little") for group in groups]))

def initgroups(username: str, gid: int, /) -> None:
    if SystemAct(23, _name(username, "character"), b"", _owner(gid, "gid"), 0, 0, 0) < 0:
        raise _failure(LastFailure())

def setpgrp() -> None:
    _call(21)

def sync() -> None:
    _act(17)

def sched_yield() -> None:
    _act(18)

def sched_get_priority_max(policy: int) -> int:
    return _act(19, policy)

def sched_get_priority_min(policy: int) -> int:
    return _act(20, policy)

def tcgetpgrp(fd: int, /) -> int:
    return _act(21, fd)

def tcsetpgrp(fd: int, pgid: int, /) -> None:
    _act(22, fd, pgid)

def sendfile(out_fd: int, in_fd: int, offset: int, count: int) -> int:
    return _act(24, out_fd, in_fd, offset, count)

def pwrite[B: (bytes, bytearray)](fd: int, buffer: B, offset: int, /) -> int:
    return _act(25, fd, offset, data=bytes(buffer))

def pread(fd: int, length: int, offset: int, /) -> bytes:
    if length < 0:
        raise _failure(22)
    return _ask(9, fd, length, offset)

def readinto(fd: int, buffer: bytearray, /) -> int:
    data = _read_part(fd, len(buffer))
    buffer[:len(data)] = data
    return len(data)

# How many bytes have room in these, which the system takes only so many of.
# Linux has nothing against no parts at all.
def _check_parts(count: int) -> None:
    if count > 1024 or count == 0 and _is_mac:
        raise _failure(22)

def _room(buffers: Sequence[bytearray]) -> int:
    _check_parts(len(buffers))
    return sum([len(buffer) for buffer in buffers])

def _spread(data: bytes, buffers: Sequence[bytearray]) -> int:
    start = 0
    for buffer in buffers:
        part = data[start:start + len(buffer)]
        buffer[:len(part)] = part
        start += len(part)
    return start

def readv(fd: int, buffers: Sequence[bytearray], /) -> int:
    return _spread(_read_part(fd, _room(buffers)), buffers)

def _joined[B: (bytes, bytearray)](buffers: Sequence[B]) -> bytes:
    _check_parts(len(buffers))
    return b"".join(buffers)

def writev[B: (bytes, bytearray)](fd: int, buffers: Sequence[B], /) -> int:
    return _write_part(fd, _joined(buffers))

def preadv(fd: int, buffers: Sequence[bytearray], offset: int, flags: int = 0, /) -> int:
    if flags != 0:
        raise NotImplementedError("preadv2: flags unavailable on this platform")
    return _spread(_ask(9, fd, _room(buffers), offset), buffers)

def pwritev[B: (bytes, bytearray)](fd: int, buffers: Sequence[B], offset: int, flags: int = 0, /) -> int:
    if flags != 0:
        raise NotImplementedError("pwritev2: flags unavailable on this platform")
    return _act(25, fd, offset, data=_joined(buffers))

def get_blocking(fd: int, /) -> bool:
    return _call(20, fd, 3) & O_NONBLOCK == 0

def set_blocking(fd: int, blocking: int, /) -> None:
    flags = _call(20, fd, 3) & ~O_NONBLOCK
    SystemControl(0, fd, 4, flags if blocking else flags | O_NONBLOCK)

def getloadavg() -> tuple[float, float, float]:
    data = _ask(3)
    one, five, fifteen = [_float(int.from_bytes(data[at:at + 8], "little")) for at in (0, 8, 16)]
    return one, five, fifteen

# The float with these bits, which is zero or an ordinary number above it.
def _float(bits: int) -> float:
    return (bits % (1 << 52) + (1 << 52)) * 2.0 ** ((bits >> 52) - 1075) if bits else 0.0

class times_result(NamedTuple):
    user: float
    system: float
    children_user: float
    children_system: float
    elapsed: float

    def __repr__(self) -> str:
        return (
            f"posix.times_result(user={self.user}, system={self.system}, children_user={self.children_user}, "
            f"children_system={self.children_system}, elapsed={self.elapsed})"
        )

def times() -> times_result:
    data, ticks = _ask(4), sysconf("SC_CLK_TCK")
    user, system, children_user, children_system, elapsed = [
        int.from_bytes(data[at:at + 8], "little", signed=True) / ticks for at in range(0, 40, 8)
    ]
    return times_result(user, system, children_user, children_system, elapsed)

class statvfs_result(NamedTuple):
    f_bsize: int
    f_frsize: int
    f_blocks: int
    f_bfree: int
    f_bavail: int
    f_files: int
    f_ffree: int
    f_favail: int
    f_flag: int
    f_namemax: int

    def __repr__(self) -> str:
        return (
            f"os.statvfs_result(f_bsize={self.f_bsize}, f_frsize={self.f_frsize}, f_blocks={self.f_blocks}, "
            f"f_bfree={self.f_bfree}, f_bavail={self.f_bavail}, f_files={self.f_files}, f_ffree={self.f_ffree}, "
            f"f_favail={self.f_favail}, f_flag={self.f_flag}, f_namemax={self.f_namemax})"
        )

def _disk(data: bytes) -> statvfs_result:
    a, b, c, d, e, f, g, h, i, j = _about_disk(data)
    return statvfs_result(a, b, c, d, e, f, g, h, i, j)

def statvfs(path: StrPath) -> statvfs_result:
    if "\0" in path:
        raise ValueError("statvfs: embedded null character in path")
    return _disk(_ask(5, path=path))

def statvfs(path: int) -> statvfs_result:
    return fstatvfs(path)

def fstatvfs(fd: int, /) -> statvfs_result:
    return _disk(_ask(6, fd))

def wait4(pid: int, options: int) -> tuple[int, int, struct_rusage]:
    data = _ask(7, pid, options)
    process, status = int.from_bytes(data[:4], "little"), int.from_bytes(data[4:8], "little")
    return process, status, _rusage(data[8:])

def wait3(options: int) -> tuple[int, int, struct_rusage]:
    return wait4(-1, options)

class waitid_result(NamedTuple):
    si_pid: int
    si_uid: int
    si_signo: int
    si_status: int
    si_code: int

    def __repr__(self) -> str:
        return (
            f"posix.waitid_result(si_pid={self.si_pid}, si_uid={self.si_uid}, si_signo={self.si_signo}, "
            f"si_status={self.si_status}, si_code={self.si_code})"
        )

def waitid(idtype: int, id: int, options: int, /) -> waitid_result | None:
    data = _ask(8, idtype, id, options)
    # Linux keeps some room before the number of the process.
    signal, _, code, pid, uid, status = [
        int.from_bytes(data[at:at + 4], "little", signed=True) for at in ((0, 4, 8, 12, 16, 20) if _is_mac else (0, 4, 8, 16, 20, 24))
    ]
    return waitid_result(pid, uid, signal, status, code) if pid != 0 else None

def WCOREDUMP(status: int, /) -> bool:
    return status & 128 != 0

def WSTOPSIG(status: int) -> int:
    return status >> 8 if _is_mac else status >> 8 & 255

def WIFSTOPPED(status: int) -> bool:
    return status & 127 == 127 and status >> 8 != 19 if _is_mac else status & 255 == 127

def WIFCONTINUED(status: int) -> bool:
    return status & 127 == 127 and status >> 8 == 19 if _is_mac else status & 0xFFFF == 0xFFFF

def ctermid() -> str:
    return "/dev/tty"

def device_encoding(fd: int) -> str | None:
    return "utf-8" if isatty(fd) else None

def getcwdb() -> bytes:
    return getcwd().encode()

def getenvb(key: bytes, default: bytes | None = None) -> bytes | None:
    return environb.get(key, default)

# `os.environ` for names and values in bytes.
class _Environb:
    def __getitem__(self, key: bytes) -> bytes:
        name = key.decode()
        if name not in _environ:
            raise KeyError(key)
        return _environ[name].encode()

    def __setitem__(self, key: bytes, value: bytes) -> None:
        _environ[key.decode()] = value.decode()

    def __delitem__(self, key: bytes) -> None:
        if key.decode() not in _environ:
            raise KeyError(key)
        del _environ[key.decode()]

    def __iter__(self) -> Iterator[bytes]:
        for name in _environ:
            yield name.encode()

    def __len__(self) -> int:
        return len(_environ)

    def __contains__(self, key: bytes) -> bool:
        return key.decode() in _environ

    def get(self, key: bytes, default: bytes | None = None) -> bytes | None:
        return self[key] if key in self else default

    def copy(self) -> dict[bytes, bytes]:
        return {name.encode(): value.encode() for name, value in _environ.items()}

    def keys(self) -> list[bytes]:
        return list(self)

    def values(self) -> list[bytes]:
        return list(self.copy().values())

    def items(self) -> list[tuple[bytes, bytes]]:
        return list(self.copy().items())

environb = _Environb()

def putenv(name: str, value: str, /) -> None:
    if "=" in name:
        raise ValueError("illegal environment variable name")
    _said[_name(name)] = _name(value), _environ.get(name)

def unsetenv(name: str, /) -> None:
    if "=" in name or not name:
        raise _failure(22)
    _said[_name(name)] = None, _environ.get(name)

def reload_environ() -> None:
    now = _environment()
    if now:
        _environ.clear()
        for entry in now[1:].split("\0"):
            name, sign, value = entry.partition("=")
            if sign:
                _environ[name] = value
        _said.clear()

# The words for a program, as the function with this name wants them.
def _words(function: str, argv: Sequence[str]) -> str:
    begins = f"{function} arg 2" if function.endswith(")") else f"{function}: argv"
    if not argv:
        raise ValueError(f"{begins} must not be empty")
    if not argv[0]:
        raise ValueError(f"{begins} first element cannot be empty")
    return "\0".join([_name(word) for word in argv])

def _variables_of(env: Mapping[str, str]) -> str:
    for name in env:
        if not name or "=" in name:
            raise ValueError("illegal environment variable name")
    return "=" + "\0".join([f"{_name(name)}={_name(env[name])}" for name in env])

def execv(path: StrPath, argv: Sequence[str], /) -> Never:
    if "\0" in path:
        raise ValueError("execv: embedded null character in path")
    raise _failure(ProcessReplace(path, _words("execv()", argv), _environment()))

def execve(path: StrPath, argv: Sequence[str], env: Mapping[str, str]) -> Never:
    if "\0" in path:
        raise ValueError("execve: embedded null character in path")
    raise _failure(ProcessReplace(path, _words("execve", argv), _variables_of(env)), repr(path))

def execvp(file: StrPath, args: Sequence[str]) -> Never:
    raise _failure(ProcessReplace(_places(file, environ), _words("execv()", args), _environment()))

def execvpe(file: StrPath, args: Sequence[str], env: Mapping[str, str]) -> Never:
    words, variables, shown = _words("execve", args), _variables_of(env), repr(file)
    reason = 0
    for place in _places(file, env).split("\0"):
        why = ProcessReplace(place, words, variables)
        # A place without such a program only counts if there is none at the others either.
        if reason in (0, 2, 20):
            reason, shown = why, shown if place == file else repr(place.encode())
    raise _failure(reason, shown)

def execl(file: StrPath, *args: str) -> Never:
    execv(file, args)

def execlp(file: StrPath, *args: str) -> Never:
    execvp(file, args)

# Where a program can be.
def _places(file: str, env: Mapping[str, str]) -> str:
    if "/" in _name(file):
        return file
    return "\0".join([join(folder, file) for folder in env.get("PATH", defpath).split(pathsep)])

# Starts a program, and waits for it if `mode` says so.
def _spawn(mode: int, places: str, args: Sequence[str], environment: str) -> int:
    if not args or not args[0]:
        raise ValueError("argv first element cannot be empty")
    process = fork()
    if process == 0:
        ProcessReplace(places, "\0".join(args), environment)
        _exit(127)
    if mode == P_NOWAIT:
        return process
    while WIFSTOPPED(status := waitpid(process, 0)[1]):
        pass
    return waitstatus_to_exitcode(status)

def spawnv(mode: int, file: StrPath, args: Sequence[str]) -> int:
    return _spawn(mode, file, args, _environment())

def spawnve(mode: int, file: StrPath, args: Sequence[str], env: Mapping[str, str]) -> int:
    return _spawn(mode, file, args, _variables_of(env))

def spawnvp(mode: int, file: StrPath, args: Sequence[str]) -> int:
    return _spawn(mode, _places(file, environ), args, _environment())

def spawnvpe(mode: int, file: StrPath, args: Sequence[str], env: Mapping[str, str]) -> int:
    return _spawn(mode, _places(file, env), args, _variables_of(env))

def spawnl(mode: int, file: StrPath, *args: str) -> int:
    return spawnv(mode, file, args)

def spawnlp(mode: int, file: StrPath, *args: str) -> int:
    return spawnvp(mode, file, args)

type _FileAction = tuple[int, ...] | tuple[int, int, str, int, int] | tuple[int | str, ...]

def posix_spawn(
    path: StrPath, argv: Sequence[str], env: Mapping[str, str], /, *,
    setpgroup: int | None = None, resetids: bool = False, setsid: bool = False,
) -> int:
    no_actions: list[tuple[int, ...]] = []
    return _posix_spawn("posix_spawn", path, path, argv, env, no_actions, setpgroup, resetids, setsid)

def posix_spawn[
    A: (tuple[int, ...], tuple[int, int], tuple[int, int, int], tuple[int, int, str, int, int], tuple[int | str, ...]),
](
    path: StrPath, argv: Sequence[str], env: Mapping[str, str], /, *, file_actions: Sequence[A],
    setpgroup: int | None = None, resetids: bool = False, setsid: bool = False,
) -> int:
    return _posix_spawn("posix_spawn", path, path, argv, env, list(file_actions), setpgroup, resetids, setsid)

def posix_spawnp(
    path: StrPath, argv: Sequence[str], env: Mapping[str, str], /, *,
    setpgroup: int | None = None, resetids: bool = False, setsid: bool = False,
) -> int:
    no_actions: list[tuple[int, ...]] = []
    places = _places(path, environ)
    return _posix_spawn("posix_spawnp", path, places, argv, env, no_actions, setpgroup, resetids, setsid)

def posix_spawnp[
    A: (tuple[int, ...], tuple[int, int], tuple[int, int, int], tuple[int, int, str, int, int], tuple[int | str, ...]),
](
    path: StrPath, argv: Sequence[str], env: Mapping[str, str], /, *, file_actions: Sequence[A],
    setpgroup: int | None = None, resetids: bool = False, setsid: bool = False,
) -> int:
    places = _places(path, environ)
    return _posix_spawn("posix_spawnp", path, places, argv, env, list(file_actions), setpgroup, resetids, setsid)

def _posix_spawn[
    A: (tuple[int, ...], tuple[int, int], tuple[int, int, int], tuple[int, int, str, int, int], tuple[int | str, ...]),
](
    function: str, path: str, places: str, argv: Sequence[str], env: Mapping[str, str],
    file_actions: list[A], setpgroup: int | None, resetids: bool, is_session: bool,
) -> int:
    words, environment = _words(function, argv), _variables_of(env)
    reads, writes = _pipe()
    process = _call(22)
    if process == 0:
        # Where nobody puts another file. The new program doesn't get it.
        answers = SystemControl(0, writes, 67 if _is_mac else 1030, 64)
        try:
            if is_session:
                setsid()
            if setpgroup is not None:
                setpgid(0, setpgroup)
            if resetids:
                setegid(getgid())
                seteuid(getuid())
            for action in file_actions:
                _change_file(action)
            why = ProcessReplace(places, words, environment)
        except OSError as error:
            why = error.errno or 0
        _write_part(answers, why.to_bytes(4, "little"))
        _exit(127)
    close(writes)
    answer = _read_part(reads, 4)
    close(reads)
    if answer:
        waitpid(process, 0)
        raise _failure(int.from_bytes(answer, "little"), repr(path))
    return process

def _change_file(action: _FileAction) -> None:
    match action:
        case (1, int(file)):
            close(file)
        case (2, int(source), int(target)):
            if source == target:
                set_inheritable(target, True)
            else:
                dup2(source, target)
        case (0, int(target), str(path), int(flags), int(mode)):
            source = open(path, flags, mode)
            if source == target:
                set_inheritable(target, True)
            else:
                dup2(source, target)
                close(source)
        case _:
            raise TypeError("Each file_actions element must be a non-empty tuple")

def login_tty(fd: int, /) -> None:
    try:
        setsid()
    except OSError:
        pass
    if SystemControl(1, fd, 0x20007461 if _is_mac else 0x540E, 0) < 0:
        raise _failure(LastFailure())
    for file in (0, 1, 2):
        dup2(fd, file)
    if fd > 2:
        close(fd)

def forkpty() -> tuple[int, int]:
    master, slave = openpty()
    process = fork()
    if process == 0:
        close(master)
        login_tty(slave)
    else:
        close(slave)
    return process, master

def fwalk(
    top: StrPath = ".", topdown: bool = True, onerror: Callable[[OSError], None] | None = None, *,
    follow_symlinks: bool = False,
) -> Iterator[tuple[str, list[str], list[str], int]]:
    for here, folders, files in _walk(top, topdown, follow_symlinks, True, onerror):
        file = open(here, O_RDONLY)
        try:
            yield here, folders, files, file
        finally:
            close(file)

# The output or the input of a command. Closing it waits for the command.
class _wrap_close:
    def __init__(self, stream: TextIOWrapper, process: int) -> None:
        self._stream = stream
        self._process = process
        self._code: int | None = None

    def close(self) -> int | None:
        self._stream.close()
        if self._code is None:
            self._code = _exit_code(waitpid(self._process, 0)[1])
        return self._code << 8 if self._code else None

    def __enter__(self) -> _wrap_close:
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    def __iter__(self) -> Iterator[str]:
        return iter(self._stream)

    @property
    def closed(self) -> bool:
        return self._stream.closed

    def read(self, size: int = -1, /) -> str:
        return self._stream.read(size)

    def readline(self) -> str:
        return self._stream.readline()

    def readlines(self) -> list[str]:
        return self._stream.readlines()

    def write(self, text: str, /) -> int:
        return self._stream.write(text)

    def writelines(self, lines: Iterable[str], /) -> None:
        self._stream.writelines(lines)

    def flush(self) -> None:
        self._stream.flush()

    def fileno(self) -> int:
        return self._stream.fileno()

    def isatty(self) -> bool:
        return self._stream.isatty()

    def readable(self) -> bool:
        return self._stream.readable()

    def writable(self) -> bool:
        return self._stream.writable()

def popen(cmd: str, mode: str = "r", buffering: int = -1) -> _wrap_close:
    if mode != "r" and mode != "w":
        raise ValueError(f"invalid mode {mode!r}")
    if buffering == 0:
        raise ValueError("popen() does not support unbuffered streams")
    reads, writes = _pipe()
    files = f"-1 {writes}" if mode == "r" else f"{reads} -1"
    process = ProcessStart("/bin/sh", f"/bin/sh\0-c\0{_name(cmd)}", "", _environment(), f"{files} -1 1 0 -1 -1 1")
    failure = LastFailure()
    close(writes if mode == "r" else reads)
    if process < 0:
        close(reads if mode == "r" else writes)
        raise _failure(failure, repr("/bin/sh"))
    return _wrap_close(_open(reads if mode == "r" else writes, mode, buffering), process)

