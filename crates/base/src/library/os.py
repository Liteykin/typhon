# Later: altsep chflags chroot confstr ctermid device_encoding environb execl execle execlp execlpe execv execve execvp execvpe fchdir fchmod fchown forkpty fwalk get_blocking getcwdb getenvb getgroups getloadavg getpriority lockf mknod PathLike pathconf posix_spawn posix_spawnp pread pwrite readv reload_environ sendfile set_blocking setegid seteuid setgid setgroups setpriority setuid spawnl spawnv statvfs sync sysconf tcgetpgrp times writev SEEK_DATA SEEK_HOLE WIFCONTINUED WIFSTOPPED WSTOPSIG WCOREDUMP popen putenv unsetenv
from builtins.system import _call, _exit_code, _failure, _goes_on, _pipe, _read_part, _wake, _write_part
from io import BufferedRandom, BufferedReader, BufferedWriter, TextIOWrapper, open as _open
from os.path import _environ, _seconds, join, split, exists, isdir, isfile, islink
from typing import Iterator, Literal, NamedTuple, StrPath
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
def OsTimes(path: str, read: int, changed: int) -> None: ...
def OsTerminal(file: int) -> int: ...
def LastFailure() -> int: ...
def SystemCall(what: int, first: int, second: int) -> int: ...
def SystemOpen(path: str, flags: int, mode: int) -> int: ...
def SysPlatform() -> str: ...
def ProcessLeave(code: int) -> None: ...
def ProcessStart(paths: str, arguments: str, folder: str, environment: str, numbers: str) -> int: ...
def SystemSeek(file: int, offset: int, whence: int) -> int: ...
def SystemText(what: int, number: int) -> str: ...

name = "posix"
linesep = "\n"
curdir = "."
pardir = ".."
extsep = "."
sep = "/"
pathsep = ":"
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

def utime(path: StrPath, times: tuple[float, float] | None = None, *, ns: tuple[int, int] | None = None) -> None:
    if times is not None and ns is not None:
        raise ValueError("utime: you may specify either 'times' or 'ns' but not both")
    if times is not None:
        OsTimes(path, _nanoseconds(times[0]), _nanoseconds(times[1]))
    elif ns is not None:
        OsTimes(path, ns[0], ns[1])
    else:
        OsChange(path, 5, 0)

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

def walk(top: StrPath, topdown: bool = True, *, followlinks: bool = False) -> Iterator[tuple[str, list[str], list[str]]]:
    return _walk(top, topdown, followlinks, True)

# Everything below a folder, where a link to another one is one, or else a file.
def _walk(top: str, topdown: bool, followlinks: bool, is_folder: bool) -> Iterator[tuple[str, list[str], list[str]]]:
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
        except OSError:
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

def fork() -> int:
    return _call(22)

def _exit(status: int) -> None:
    ProcessLeave(status)

def abort() -> None:
    _call(4, getpid(), 6)

def system(command: str) -> int:
    process = ProcessStart("/bin/sh", f"sh\0-c\0{command}", "", "", "-1 -1 -1 0 0 -1 -1 1")
    if process < 0:
        raise _failure(LastFailure())
    return waitpid(process, 0)[1]
