# Windows: msvcrt
# Later: CRT_ASSEMBLY_VERSION
# What the C library of Windows has for files and for keys that somebody presses.
from builtins.system import SystemCall, _call

LK_UNLCK = 0
LK_LOCK = 1
LK_NBLCK = 2
LK_RLCK = 3
LK_NBRLCK = 4
SEM_FAILCRITICALERRORS = 1
SEM_NOGPFAULTERRORBOX = 2
SEM_NOALIGNMENTFAULTEXCEPT = 4
SEM_NOOPENFILEERRORBOX = 0x8000

def locking(fd: int, mode: int, nbytes: int, /) -> None:
    _call(40, fd, mode << 32 | nbytes & 0xFFFFFFFF)

def setmode(fd: int, mode: int, /) -> int:
    return _call(41, fd, mode)

def open_osfhandle(handle: int, flags: int, /) -> int:
    return _call(42, handle, flags)

def get_osfhandle(fd: int, /) -> int:
    return _call(43, fd)

def heapmin() -> None:
    _call(44)

def SetErrorMode(mode: int, /) -> int:
    return SystemCall(45, mode, 0)

def GetErrorMode() -> int:
    return SystemCall(46, 0, 0)

def kbhit() -> int:
    return SystemCall(47, 0, 0)

# Those with a `w` have a character, and the others one byte of it. The ones with an `e` also show it.
def getch() -> bytes:
    return bytes([SystemCall(48, 0, 0) & 255])

def getche() -> bytes:
    return bytes([SystemCall(48, 1, 0) & 255])

def getwch() -> str:
    return chr(SystemCall(48, 2, 0))

def getwche() -> str:
    return chr(SystemCall(48, 3, 0))

def putch(char: bytes, /) -> None:
    SystemCall(49, 0, _byte(char, "putch"))

def putwch(unicode_char: str, /) -> None:
    SystemCall(49, 1, _unit(unicode_char, "putwch"))

def ungetch(char: bytes, /) -> None:
    _call(50, 0, _byte(char, "ungetch"))

def ungetwch(unicode_char: str, /) -> None:
    _call(50, 1, _unit(unicode_char, "ungetwch"))

def _byte(char: bytes, function: str) -> int:
    if len(char) != 1:
        raise TypeError(f"{function}(): argument must be a byte string of length 1, not a bytes object of length {len(char)}")
    return char[0]

def _unit(char: str, function: str) -> int:
    if len(char) != 1:
        raise TypeError(f"{function}(): argument must be a unicode character, not a string of length {len(char)}")
    if ord(char) >= 0x10000:
        raise TypeError(f"{function}(): argument must be a unicode character, not a string of length 2")
    return ord(char)
