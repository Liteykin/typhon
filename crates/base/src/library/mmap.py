# Later: mmap.resize mmap.__buffer__
# Later on Windows: mmap
# macOS: MADV_FREE_REUSABLE MADV_FREE_REUSE MAP_HASSEMAPHORE MAP_JIT MAP_NOCACHE MAP_NOEXTEND MAP_RESILIENT_CODESIGN MAP_RESILIENT_MEDIA MAP_TPRO MAP_TRANSLATED_ALLOW_EXECUTE MAP_UNIX03
# Linux: MADV_DODUMP MADV_DOFORK MADV_DONTDUMP MADV_DONTFORK MADV_HUGEPAGE MADV_HWPOISON MADV_MERGEABLE MADV_NOHUGEPAGE MADV_REMOVE MADV_UNMERGEABLE MAP_DENYWRITE MAP_EXECUTABLE MAP_POPULATE MAP_STACK
# Files as memory, and memory that processes share.
import sys
from array import _count_of
from builtins.system import LastFailure, SystemControl, _failure
from builtins.values import slice
from os import close as _close, dup, fstat, sysconf
from stat import S_ISREG
from typing import Iterator, final

def RefuseLater(allowed: bool, text: str) -> None: ...
def SharedStarts(size: int, allow: int, flags: int, file: int, offset: int) -> int: ...
def SharedEnds(number: int) -> None: ...
def SharedPart(number: int, start: int, stop: int) -> bytes: ...
def SharedByte(number: int, at: int) -> int: ...
def SharedPut(number: int, at: int, data: bytes) -> None: ...
def SharedPutByte(number: int, at: int, byte: int) -> None: ...
def SharedShift(number: int, to: int, start: int, stop: int) -> None: ...
def SharedFind(number: int, part: bytes, start: int, stop: int, is_last: int) -> int: ...
def SharedSave(number: int, start: int, stop: int, how: int) -> int: ...
def SharedAdvise(number: int, start: int, stop: int, what: int) -> int: ...

_IS_MAC = sys.platform == "darwin"

error = OSError

PAGESIZE: int = sysconf("SC_PAGESIZE")
ALLOCATIONGRANULARITY = PAGESIZE

ACCESS_DEFAULT = 0
ACCESS_READ = 1
ACCESS_WRITE = 2
ACCESS_COPY = 3
PROT_READ = 1
PROT_WRITE = 2
PROT_EXEC = 4
MS_ASYNC = 1
MS_INVALIDATE = 2
MS_SYNC = 16 if _IS_MAC else 4
MAP_SHARED = 1
MAP_PRIVATE = 2
MAP_32BIT = 32768 if _IS_MAC else 64
MAP_ANON = 4096 if _IS_MAC else 32
MAP_ANONYMOUS = MAP_ANON
MAP_NORESERVE = 64 if _IS_MAC else 16384
MAP_NOEXTEND = 256
MAP_HASSEMAPHORE = 512
MAP_NOCACHE = 1024
MAP_JIT = 2048
MAP_RESILIENT_CODESIGN = 8192
MAP_RESILIENT_MEDIA = 16384
MAP_TRANSLATED_ALLOW_EXECUTE = 131072
MAP_UNIX03 = 262144
MAP_TPRO = 524288
MAP_DENYWRITE = 2048
MAP_EXECUTABLE = 4096
MAP_POPULATE = 32768
MAP_STACK = 131072
MADV_NORMAL = 0
MADV_RANDOM = 1
MADV_SEQUENTIAL = 2
MADV_WILLNEED = 3
MADV_DONTNEED = 4
MADV_FREE = 5 if _IS_MAC else 8
MADV_FREE_REUSABLE = 7
MADV_FREE_REUSE = 8
MADV_REMOVE = 9
MADV_DONTFORK = 10
MADV_DOFORK = 11
MADV_MERGEABLE = 12
MADV_UNMERGEABLE = 13
MADV_HUGEPAGE = 14
MADV_NOHUGEPAGE = 15
MADV_DONTDUMP = 16
MADV_DODUMP = 17
MADV_HWPOISON = 100

_ACCESSES = ("ACCESS_DEFAULT", "ACCESS_READ", "ACCESS_WRITE", "ACCESS_COPY")
# What puts a file on its disk on macOS.
_FULL_SYNC = 51

# The memory and the file that somebody has to give back.
@final
class _Shared:
    def __init__(self) -> None:
        self.number = -1
        self.file = -1

    def close(self) -> None:
        if self.number >= 0:
            SharedEnds(self.number)
            self.number = -1
        if self.file >= 0:
            _close(self.file)
            self.file = -1

    def __del__(self) -> None:
        self.close()

class mmap:
    def __init__(self, fileno: int, length: int, flags: int = MAP_SHARED, prot: int = PROT_WRITE | PROT_READ,
                 access: int = ACCESS_DEFAULT, offset: int = 0, *, trackfd: bool = True) -> None:
        self._shared = _Shared()
        self._size = 0
        self._at = 0
        self._access = access
        self._offset = offset
        self._keeps_file = trackfd
        if length < 0:
            raise OverflowError("memory mapped length must be positive")
        if offset < 0:
            raise OverflowError("memory mapped offset must be positive")
        if access != ACCESS_DEFAULT and (flags != MAP_SHARED or prot != PROT_WRITE | PROT_READ):
            raise ValueError("mmap can't specify both access and flags, prot.")
        if access == ACCESS_READ:
            prot = PROT_READ
        elif access == ACCESS_COPY:
            flags = MAP_PRIVATE
        elif access == ACCESS_DEFAULT:
            if prot & (PROT_READ | PROT_WRITE) != PROT_READ | PROT_WRITE:
                self._access = ACCESS_WRITE if prot & PROT_WRITE else ACCESS_READ
        elif access != ACCESS_WRITE:
            raise ValueError("mmap invalid access parameter.")
        if fileno != -1:
            if _IS_MAC:
                SystemControl(0, fileno, _FULL_SYNC, 0)
            details = fstat(fileno)
            if S_ISREG(details.st_mode):
                size = details.st_size
                if length == 0:
                    if size == 0:
                        raise ValueError("cannot mmap an empty file")
                    if offset >= size:
                        raise ValueError("mmap offset is greater than file size")
                    length = size - offset
                elif offset > size or size - offset < length:
                    raise ValueError("mmap length is greater than file size")
            if trackfd:
                self._shared.file = dup(fileno)
        number = SharedStarts(length, prot, flags, fileno, offset)
        if number < 0:
            raise _failure(LastFailure())
        self._shared.number = number
        self._size = length

    def _open(self) -> int:
        number = self._shared.number
        if number < 0:
            raise ValueError("mmap closed or invalid")
        return number

    # The same for whoever wants to change it.
    def _writable(self) -> int:
        number = self._open()
        if self._access == ACCESS_READ:
            raise TypeError("mmap can't modify a readonly memory map.")
        return number

    def __repr__(self) -> str:
        if self._shared.number < 0:
            return "<mmap.mmap closed=True>"
        return (f"<mmap.mmap closed=False, access={_ACCESSES[self._access]}, length={self._size}, pos={self._at}, "
                f"offset={self._offset}>")

    def __enter__(self) -> mmap:
        self._open()
        return self

    def __exit__(self, *exc: object) -> None:
        self.close()

    def __len__(self) -> int:
        self._open()
        return self._size

    # What `bytes(memory)` calls.
    def __bytes__(self) -> bytes:
        return self[:]

    # Single items are `bytes` here, and numbers everywhere else.
    def __iter__(self) -> Iterator[bytes]:
        at = 0
        while at < len(self):
            yield SharedPart(self._shared.number, at, at + 1)
            at += 1

    def __contains__(self, item: bytes) -> bool:
        return len(item) == 1 and self.find(item, 0) >= 0

    def _place(self, key: int) -> int:
        place = key + self._size if key < 0 else key
        if place < 0 or place >= self._size:
            raise IndexError("mmap index out of range")
        return place

    def __getitem__(self, key: int) -> int:
        number = self._open()
        return SharedByte(number, self._place(key))

    def __getitem__(self, key: slice) -> bytes:
        number = self._open()
        start, stop, step = key.indices(self._size)
        if step == 1:
            return SharedPart(number, start, max(start, stop))
        return SharedPart(number, 0, self._size)[key]

    def __setitem__(self, key: int, value: int) -> None:
        number = self._writable()
        place = self._place(key)
        if value < 0 or value > 255:
            raise ValueError("mmap item value must be in range(0, 256)")
        SharedPutByte(number, place, value)

    def __setitem__(self, key: slice, value: bytes | bytearray) -> None:
        number = self._writable()
        start, stop, step = key.indices(self._size)
        if len(value) != _count_of(start, stop, step):
            raise IndexError("mmap slice assignment is wrong size")
        if step == 1:
            SharedPut(number, start, bytes(value))
            return
        for place, byte in zip(range(start, stop, step), value):
            SharedPutByte(number, place, byte)

    @property
    def closed(self) -> bool:
        return self._shared.number < 0

    def close(self) -> None:
        self._shared.close()

    def _find(self, sub: bytes | bytearray, start: int | None, end: int | None, is_last: int) -> int:
        number = self._open()
        start, end, _ = slice(self._at if start is None else start, end).indices(self._size)
        return SharedFind(number, bytes(sub), start, end, is_last) if start <= end else -1

    def find(self, sub: bytes | bytearray, start: int | None = None, end: int | None = None, /) -> int:
        return self._find(sub, start, end, 0)

    def rfind(self, sub: bytes | bytearray, start: int | None = None, end: int | None = None, /) -> int:
        return self._find(sub, start, end, 1)

    def flush(self, offset: int = 0, size: int | None = None, /, *, flags: int = MS_SYNC) -> None:
        number = self._open()
        length = self._size - offset if size is None else size
        if length < 0 or offset < 0 or self._size - offset < length:
            raise ValueError("flush values out of range")
        if self._access != ACCESS_READ and self._access != ACCESS_COPY:
            if SharedSave(number, offset, offset + length, flags) < 0:
                raise _failure(LastFailure())

    def madvise(self, option: int, start: int = 0, length: int | None = None, /) -> None:
        number = self._open()
        size = self._size if length is None else length
        if start < 0 or start >= self._size:
            raise ValueError("madvise start out of bounds")
        if size < 0:
            raise ValueError("madvise length invalid")
        if SharedAdvise(number, start, min(start + size, self._size), option) < 0:
            raise _failure(LastFailure())

    def move(self, dest: int, src: int, count: int, /) -> None:
        number = self._writable()
        if dest < 0 or src < 0 or count < 0 or self._size - dest < count or self._size - src < count:
            raise ValueError("source, destination, or count out of range")
        SharedShift(number, dest, src, src + count)

    def read(self, n: int | None = None, /) -> bytes:
        number = self._open()
        rest = max(self._size - self._at, 0)
        count = rest if n is None or n < 0 or n > rest else n
        self._at += count
        return SharedPart(number, self._at - count, self._at)

    def read_byte(self) -> int:
        number = self._open()
        if self._at >= self._size:
            raise ValueError("read byte out of range")
        self._at += 1
        return SharedByte(number, self._at - 1)

    def readline(self) -> bytes:
        end = SharedFind(self._open(), b"\n", self._at, self._size, 0)
        return self.read(None if end < 0 else end + 1 - self._at)

    def seek(self, pos: int, whence: int = 0, /) -> int:
        self._open()
        if whence < 0 or whence > 2:
            raise ValueError("unknown seek type")
        place = pos + (0 if whence == 0 else self._at if whence == 1 else self._size)
        if place < 0 or place > self._size:
            raise ValueError("seek out of range")
        self._at = place
        return place

    def seekable(self) -> bool:
        return True

    def set_name(self, name: str, /) -> None:
        self._open()
        RefuseLater(_IS_MAC, "a name for memory on Linux")
        raise NotImplementedError("Annotation of mmap is not supported on this platform")

    def size(self) -> int:
        self._open()
        if self._shared.file >= 0:
            return fstat(self._shared.file).st_size
        if not self._keeps_file:
            raise ValueError("can't get size with trackfd=False")
        return self._size

    def tell(self) -> int:
        self._open()
        return self._at

    def write(self, data: bytes | bytearray, /) -> int:
        number = self._writable()
        size = len(data)
        if self._size - self._at < size:
            raise ValueError("data out of range")
        SharedPut(number, self._at, bytes(data))
        self._at += size
        return size

    def write_byte(self, byte: int, /) -> None:
        if byte < 0:
            raise OverflowError("unsigned byte integer is less than minimum")
        if byte > 255:
            raise OverflowError("unsigned byte integer is greater than maximum")
        number = self._writable()
        if self._at >= self._size:
            raise ValueError("write byte out of range")
        SharedPutByte(number, self._at, byte)
        self._at += 1
