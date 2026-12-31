# Unix: resource
# What this program may use, and what it used.
import sys
from builtins.system import _call, _record
from typing import NamedTuple

_IS_MAC = sys.platform == "darwin"
_LARGEST = 9223372036854775807

RLIMIT_CPU = 0
RLIMIT_FSIZE = 1
RLIMIT_DATA = 2
RLIMIT_STACK = 3
RLIMIT_CORE = 4
RLIMIT_AS = 5 if _IS_MAC else 9
RLIMIT_RSS = 5
RLIMIT_MEMLOCK = 6 if _IS_MAC else 8
RLIMIT_NPROC = 7 if _IS_MAC else 6
RLIMIT_NOFILE = 8 if _IS_MAC else 7
RLIM_INFINITY = _LARGEST if _IS_MAC else -1
RLIM_SAVED_CUR = RLIM_INFINITY
RLIM_SAVED_MAX = RLIM_INFINITY
RUSAGE_SELF = 0
RUSAGE_CHILDREN = -1

error = OSError

class struct_rusage(NamedTuple):
    ru_utime: float
    ru_stime: float
    ru_maxrss: int
    ru_ixrss: int
    ru_idrss: int
    ru_isrss: int
    ru_minflt: int
    ru_majflt: int
    ru_nswap: int
    ru_inblock: int
    ru_oublock: int
    ru_msgsnd: int
    ru_msgrcv: int
    ru_nsignals: int
    ru_nvcsw: int
    ru_nivcsw: int

    def __repr__(self) -> str:
        return (
            f"resource.struct_rusage(ru_utime={self.ru_utime}, ru_stime={self.ru_stime}, ru_maxrss={self.ru_maxrss}, "
            f"ru_ixrss={self.ru_ixrss}, ru_idrss={self.ru_idrss}, ru_isrss={self.ru_isrss}, ru_minflt={self.ru_minflt}, "
            f"ru_majflt={self.ru_majflt}, ru_nswap={self.ru_nswap}, ru_inblock={self.ru_inblock}, ru_oublock={self.ru_oublock}, "
            f"ru_msgsnd={self.ru_msgsnd}, ru_msgrcv={self.ru_msgrcv}, ru_nsignals={self.ru_nsignals}, ru_nvcsw={self.ru_nvcsw}, "
            f"ru_nivcsw={self.ru_nivcsw})"
        )

def _numbers(data: bytes, count: int) -> list[int]:
    return [int.from_bytes(data[at:at + 8], "little", signed=True) for at in range(0, 8 * count, 8)]

def _check(resource: int) -> None:
    if not 0 <= resource < (9 if _IS_MAC else 16):
        raise ValueError("invalid resource specified")

def getrlimit(resource: int, /) -> tuple[int, int]:
    _check(resource)
    soft, hard = _numbers(_record(3, resource), 2)
    return soft, hard

def setrlimit(resource: int, limits: tuple[int, int], /) -> None:
    _check(resource)
    data = b"".join([number.to_bytes(8, "little", signed=True) for number in limits])
    try:
        _record(4, resource, 0, data)
    except PermissionError:
        raise ValueError("not allowed to raise maximum limit") from None
    except OSError as error:
        if limits[0] % (1 << 64) > limits[1] % (1 << 64):
            raise ValueError("current limit exceeds maximum limit") from None
        raise error

def getrusage(who: int, /) -> struct_rusage:
    if who not in (RUSAGE_SELF, RUSAGE_CHILDREN) and (_IS_MAC or who != 1):
        raise ValueError("invalid who parameter")
    return _rusage(_record(2, who))

def _rusage(data: bytes) -> struct_rusage:
    # The microseconds have only four bytes on some systems.
    times = [int.from_bytes(data[at:at + 8], "little") + int.from_bytes(data[at + 8:at + 12], "little") * 1e-6 for at in (0, 16)]
    a, b, c, d, e, f, g, h, i, j, k, l, m, n = _numbers(data[32:], 14)
    return struct_rusage(times[0], times[1], a, b, c, d, e, f, g, h, i, j, k, l, m, n)

def getpagesize() -> int:
    return _call(23, 29 if _IS_MAC else 30)
