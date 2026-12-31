# Unix: fcntl
# Later: DN_ACCESS F_ADD_SEALS
# macOS: F_FULLFSYNC F_GETNOSIGPIPE F_GETPATH F_NOCACHE F_RDAHEAD F_SETNOSIGPIPE
# Locks and settings of open files.
import sys
from io import TextIOWrapper
from builtins.system import SystemControl, LastFailure, _call, _failure, _number_of_file, _record

_IS_MAC = sys.platform == "darwin"

FD_CLOEXEC = 1
FASYNC = 64 if _IS_MAC else 8192
F_DUPFD = 0
F_GETFD = 1
F_SETFD = 2
F_GETFL = 3
F_SETFL = 4
F_DUPFD_CLOEXEC = 67 if _IS_MAC else 1030
F_FULLFSYNC = 51
F_GETNOSIGPIPE = 74
F_GETPATH = 50
F_NOCACHE = 48
F_RDAHEAD = 45
F_SETNOSIGPIPE = 73
F_GETLEASE = 107 if _IS_MAC else 1025
F_GETLK = 7 if _IS_MAC else 5
F_GETOWN = 5 if _IS_MAC else 9
F_OFD_GETLK = 92 if _IS_MAC else 36
F_OFD_SETLK = 90 if _IS_MAC else 37
F_OFD_SETLKW = 91 if _IS_MAC else 38
F_SETLEASE = 106 if _IS_MAC else 1024
F_SETOWN = 6 if _IS_MAC else 8
F_SETLK = 8 if _IS_MAC else 6
F_SETLKW = 9 if _IS_MAC else 7
F_RDLCK = 1 if _IS_MAC else 0
F_UNLCK = 2
F_WRLCK = 3 if _IS_MAC else 1
LOCK_SH = 1
LOCK_EX = 2
LOCK_NB = 4
LOCK_UN = 8

def _controlled(is_device: int, fd: int | TextIOWrapper, what: int, arg: int) -> int:
    result = SystemControl(is_device, _number_of_file(fd), what, arg)
    if result < 0:
        raise _failure(LastFailure())
    return result

def fcntl(fd: int | TextIOWrapper, cmd: int, arg: int = 0, /) -> int:
    return _controlled(0, fd, cmd, arg)

def fcntl(fd: int | TextIOWrapper, cmd: int, arg: bytes, /) -> bytes:
    if len(arg) > 1024:
        raise ValueError("fcntl argument 3 is too long")
    return _record(6, _number_of_file(fd), cmd, arg)[:len(arg)]

def ioctl(fd: int | TextIOWrapper, request: int, arg: int = 0, mutate_flag: bool = True, /) -> int:
    return _controlled(1, fd, request, arg)

def ioctl(fd: int | TextIOWrapper, request: int, arg: bytes, mutate_flag: bool = True, /) -> bytes:
    if len(arg) > 1024:
        raise ValueError("ioctl argument 3 is too long")
    return _record(5, _number_of_file(fd), request, arg)[:len(arg)]

def flock(fd: int | TextIOWrapper, operation: int, /) -> None:
    _call(30, _number_of_file(fd), operation)

# The record for a lock has the parts in another order on each system.
def lockf(fd: int | TextIOWrapper, cmd: int, len: int = 0, start: int = 0, whence: int = 0, /) -> None:
    if cmd == LOCK_UN:
        kind = F_UNLCK
    elif cmd & LOCK_SH:
        kind = F_RDLCK
    elif cmd & LOCK_EX:
        kind = F_WRLCK
    else:
        raise ValueError("unrecognized lockf argument")
    kinds = kind.to_bytes(2, "little") + whence.to_bytes(2, "little")
    places = start.to_bytes(8, "little", signed=True) + len.to_bytes(8, "little", signed=True)
    data = places + bytes(4) + kinds if _IS_MAC else kinds + bytes(4) + places + bytes(8)
    _record(6, _number_of_file(fd), F_SETLK if cmd & LOCK_NB else F_SETLKW, data)
