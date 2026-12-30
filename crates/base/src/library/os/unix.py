# What `os` has only on Unix.
from builtins.environ import _environment
from builtins.system import _exit_code
from resource import _rusage, struct_rusage
from typing import Mapping, Sequence
def RefuseLater(allowed: bool, text: str) -> None: ...
def SysPlatform() -> str: ...
def OsOwner(path: str, user: int, group: int, follows: int) -> None: ...
def ProcessReplace(paths: str, arguments: str, environment: str) -> int: ...
def SystemAct(what: int, text: str, data: bytes, a: int, b: int, c: int, d: int) -> int: ...
def SystemAsk(what: int, text: str, a: int, b: int, c: int) -> bytes: ...
def SystemControl(is_device: int, file: int, what: int, argument: int) -> int: ...
_is_mac = SysPlatform() == "darwin"
# How `tempfile` opens its files: for bytes, not for other programs, and to be deleted by the system.
_FOR_BYTES = 0
_OWN = O_CLOEXEC
_DELETED = 0
name = "posix"
linesep = "\n"
supports_bytes_environ = True
P_NOWAITO = 1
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

# What a folder says about a file, for `DirEntry.stat`.
def _listed(path: str) -> stat_result:
    return lstat(path)

def _owner(number: int, what: str) -> int:
    if number >= 1 << 63:
        raise OverflowError(f"{what} is greater than maximum")
    if not -1 <= number <= 0xFFFFFFFF:
        raise OverflowError(f"{what} is less than minimum")
    return number

def chown(path: StrPath, uid: int, gid: int, *, follow_symlinks: bool = True) -> None:
    OsOwner(path, _owner(uid, "uid"), _owner(gid, "gid"), int(follow_symlinks))

def lchown(path: StrPath, uid: int, gid: int) -> None:
    OsOwner(path, _owner(uid, "uid"), _owner(gid, "gid"), 0)

def mkfifo(path: StrPath, mode: int = 0o666) -> None:
    OsChange(path, 9, mode)

# Makes a pipe with a name for `tarfile`, if this kind of system has them.
def _make_pipe(path: str) -> bool:
    mkfifo(path)
    return True

def pipe2(flags: int, /) -> tuple[int, int]:
    if flags & ~(O_NONBLOCK | O_CLOEXEC):
        raise _failure(22)
    files = _pipe()
    for file in files:
        set_inheritable(file, flags & O_CLOEXEC == 0)
        if flags & O_NONBLOCK:
            set_blocking(file, False)
    return files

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

def killpg(pgid: int, signal: int, /) -> None:
    _call(5, pgid, signal)
    _wake()

def wait() -> tuple[int, int]:
    return waitpid(-1, 0)

def WIFEXITED(status: int) -> bool:
    return status % 128 == 0

def WEXITSTATUS(status: int) -> int:
    return status // 256 % 256

def WIFSIGNALED(status: int) -> bool:
    return 0 < status % 128 < 127

def WTERMSIG(status: int) -> int:
    return status % 128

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

def getenvb(key: bytes, default: bytes | None = None) -> bytes | None:
    return environb.get(key, default)

# `os.environ` for names and values in bytes.
class _Environb:
    def __getitem__(self, key: bytes) -> bytes:
        name = key.decode()
        if name not in environ:
            raise KeyError(key)
        return environ[name].encode()

    def __setitem__(self, key: bytes, value: bytes) -> None:
        environ[key.decode()] = value.decode()

    def __delitem__(self, key: bytes) -> None:
        if key.decode() not in environ:
            raise KeyError(key)
        del environ[key.decode()]

    def __iter__(self) -> Iterator[bytes]:
        for name in environ:
            yield name.encode()

    def __len__(self) -> int:
        return len(environ)

    def __contains__(self, key: bytes) -> bool:
        return key.decode() in environ

    def get(self, key: bytes, default: bytes | None = None) -> bytes | None:
        return self[key] if key in self else default

    def copy(self) -> dict[bytes, bytes]:
        return {name.encode(): value.encode() for name, value in environ.items()}

    def keys(self) -> list[bytes]:
        return list(self)

    def values(self) -> list[bytes]:
        return list(self.copy().values())

    def items(self) -> list[tuple[bytes, bytes]]:
        return list(self.copy().items())

environb = _Environb()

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
    raise _failure(ProcessReplace(_places(file, environ.copy()), _words("execv()", args), _environment()))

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

def _name(name: str, what: str = "byte") -> str:
    if "\0" in name:
        raise ValueError(f"embedded null {what}")
    return name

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
    return _spawn(mode, _places(file, environ.copy()), args, _environment())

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
    places = _places(path, environ.copy())
    return _posix_spawn("posix_spawnp", path, places, argv, env, no_actions, setpgroup, resetids, setsid)

def posix_spawnp[
    A: (tuple[int, ...], tuple[int, int], tuple[int, int, int], tuple[int, int, str, int, int], tuple[int | str, ...]),
](
    path: StrPath, argv: Sequence[str], env: Mapping[str, str], /, *, file_actions: Sequence[A],
    setpgroup: int | None = None, resetids: bool = False, setsid: bool = False,
) -> int:
    places = _places(path, environ.copy())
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

def waitstatus_to_exitcode(status: int) -> int:
    if status % 256 == 127:
        raise ValueError(f"process stopped by delivery of signal {status // 256 % 256}")
    return _exit_code(status)

def abort() -> None:
    _call(4, getpid(), 6)

def system(command: str) -> int:
    process = ProcessStart("/bin/sh", f"sh\0-c\0{_name(command)}", "", _environment(), "-1 -1 -1 0 0 -1 -1 1")
    if process < 0:
        raise _failure(LastFailure())
    return waitpid(process, 0)[1]

# The shell for `popen`, with files for its input and output, or -1 for those of this program.
def _start_shell(command: str, reads: int, writes: int) -> int:
    words = f"/bin/sh\0-c\0{_name(command)}"
    process = ProcessStart("/bin/sh", words, "", _environment(), f"{reads} {writes} -1 1 0 -1 -1 1")
    if process < 0:
        raise _failure(LastFailure(), repr("/bin/sh"))
    return process

def _end_of_shell(process: int) -> int:
    return _exit_code(waitpid(process, 0)[1]) << 8
