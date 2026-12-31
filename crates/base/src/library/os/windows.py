# What `os` has only on Windows, or with other numbers than elsewhere.
from builtins.environ import _environment
from builtins.programs import _launched, _result_of  # if named
name = "nt"
linesep = "\r\n"
supports_bytes_environ = False
O_APPEND = 0x8
O_BINARY = 0x8000
O_CREAT = 0x100
O_EXCL = 0x400
O_NOINHERIT = 0x80
O_RANDOM = 0x10
O_SEQUENTIAL = 0x20
O_SHORT_LIVED = 0x1000
O_TEMPORARY = 0x40
O_TEXT = 0x4000
O_TRUNC = 0x200
P_OVERLAY = 2
P_NOWAITO = 3
P_DETACH = 4
TMP_MAX = 2147483647
# How `tempfile` opens its files: for bytes, not for other programs, and to be deleted by the system.
_FOR_BYTES = O_BINARY
_OWN = O_NOINHERIT
_DELETED = O_TEMPORARY

# What a folder says about a file, for `DirEntry.stat`. That is less than the file itself says.
def _listed(path: str) -> stat_result:
    found = lstat(path)
    # Only a folder has this bit.
    if not found.st_mode & 0o40000:
        found.st_mode &= ~0o111
    found.st_ino = found.st_dev = found.st_nlink = 0
    return found

def process_cpu_count() -> int | None:
    return cpu_count()

def waitstatus_to_exitcode(status: int) -> int:
    return status // 256

def abort() -> None:
    # How Windows says that a program gave up.
    ProcessLeave(-1073740791)

def system(command: str) -> int:
    if "\0" in command:
        raise ValueError("embedded null character")
    shell = environ.get("COMSPEC", "cmd.exe")
    process = ProcessStart(shell, f"{shell} /c {command}", "", _environment(), "-1 -1 -1 0 0 0 0")
    if process < 0:
        raise _failure(LastFailure())
    code = _call(51, process, -1)
    _call(54, process)
    return code - (code >> 31 << 32)

# The shell for `popen`, with files for its input and output, or -1 for those of this program.
def _start_shell(command: str, reads: int, writes: int) -> int:
    return _launched([command], "", True, None, None, [reads, writes, -1], True, [0, 0, 0])

def _end_of_shell(process: int) -> int:
    return _result_of(process, True) or 0

# Makes a pipe with a name for `tarfile`, if this kind of system has them.
def _make_pipe(path: str) -> bool:
    return False
