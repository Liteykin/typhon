# Only on Unix: there is no `mmap` on Windows yet.
"""`mmap`: files as memory, and memory without a file."""
import mmap
import os
import tempfile
from collections.abc import Callable


def tell(what: str, run: Callable[[], object]) -> None:
    try:
        print(what, run())
    except (IndexError, OSError, OverflowError, TypeError, ValueError) as error:
        print(what, type(error).__name__, error)


empty = mmap.mmap(-1, 10)
print(empty.write(b"abc"), empty.tell(), len(empty), empty.size(), empty, empty.seekable(), empty.closed)
print(empty[0], empty[-10], empty[:3], empty[::-3], empty[2:0:-1], empty[5:2], empty[20:], empty[-1:-20:-4], bytes(empty))
print(list(empty)[:4], b"b" in empty, b"bc" in empty, b"x" in empty)
print(empty.seek(0), empty.seek(2, 1), empty.seek(-3, 2), empty.seek(10), empty.read(), empty.readline())
empty[1] = 66
empty[3:6] = b"def"
empty[::5] = bytearray(b"AF")
empty[4:4] = b""
print(empty[:], empty.find(b"A"), empty.find(b"A", 0), empty.find(b"\0", 0), empty.rfind(b"\0", 0))
print(empty.find(b"d", -20, 3), empty.find(b"d", -20, 4), empty.find(b"", 3, 2), empty.find(b"", 3), empty.rfind(b""))
empty.seek(0)
print(empty.find(b"cd"), empty.rfind(b"cd", 0, -1), empty.rfind(bytearray(b"cd"), 3), empty.find(b"c" * 20))
empty.move(5, 0, 5)
print(empty[:], empty.read_byte(), empty.read(2), empty.read(-1), empty.read(None))
empty.seek(8)
empty.write_byte(33)
print(empty.tell(), empty.madvise(mmap.MADV_WILLNEED), empty.flush(), empty.flush(0, 5))
tell("index", lambda: empty[10])
tell("index", lambda: empty.__setitem__(-11, 0))
tell("item", lambda: empty.__setitem__(0, 256))
tell("slice", lambda: empty.__setitem__(slice(0, 2), b"abc"))
tell("write", lambda: empty.write(b"xy"))
tell("byte", lambda: empty.write_byte(256))
tell("byte", lambda: empty.write_byte(-1))
empty.seek(10)
tell("byte", lambda: empty.write_byte(1))
tell("byte", empty.read_byte)
tell("seek", lambda: empty.seek(0, 5))
tell("seek", lambda: empty.seek(11))
tell("seek", lambda: empty.seek(-1))
tell("move", lambda: empty.move(5, 0, 6))
tell("move", lambda: empty.move(-1, 0, 1))
tell("madvise", lambda: empty.madvise(mmap.MADV_NORMAL, 10))
tell("madvise", lambda: empty.madvise(mmap.MADV_NORMAL, 0, -1))
tell("flush", lambda: empty.flush(5, 6))
empty.close()
empty.close()
print(empty, empty.closed)
for what, run in {"read": empty.read, "tell": empty.tell, "size": empty.size, "enter": empty.__enter__}.items():
    tell(what, run)

tell("file", lambda: mmap.mmap(9999, 10))
tell("length", lambda: mmap.mmap(-1, 0))
tell("length", lambda: mmap.mmap(-1, -1))
tell("offset", lambda: mmap.mmap(-1, 10, offset=-1))
tell("access", lambda: mmap.mmap(-1, 10, access=9))
tell("both", lambda: mmap.mmap(-1, 10, flags=mmap.MAP_PRIVATE, access=mmap.ACCESS_READ))

folder = tempfile.mkdtemp()
path = os.path.join(folder, "data")
with open(path, "w+b") as file:
    tell("empty", lambda: mmap.mmap(file.fileno(), 0))
    file.write(b"first line\nsecond line\nthe end")
    file.flush()
    number = file.fileno()
    with mmap.mmap(number, 0) as all, mmap.mmap(number, 0, access=mmap.ACCESS_READ) as fixed:
        print(all, fixed, all.size())
        print(fixed.readline(), fixed.readline(), fixed.tell(), fixed.readline(), fixed.readline())
        all[:5] = b"FIRST"
        print(fixed[:10], os.pread(number, 10, 0))
        with mmap.mmap(number, 5, access=mmap.ACCESS_COPY) as own:
            own[0] = 0
            print(own[:], all[:5], own, own.flush())
        for change in (lambda: fixed.write(b""), lambda: fixed.write_byte(1), lambda: fixed.move(0, 0, 1)):
            tell("fixed", change)
        tell("fixed", lambda: fixed.__setitem__(0, 1))
        tell("fixed", lambda: fixed.__setitem__(slice(0, 1), b"a"))
        print(fixed.flush())
        # The file gets longer, but the memory doesn't.
        file.write(b" of it")
        file.flush()
        print(all.size(), len(all))
    print(all.closed, fixed.closed)
    print(mmap.mmap(number, 4, prot=mmap.PROT_READ), mmap.mmap(number, 4, flags=mmap.MAP_PRIVATE)[:])
    loose = mmap.mmap(number, 0, trackfd=False)
    tell("size", loose.size)
    tell("long", lambda: mmap.mmap(number, 1000))
    tell("far", lambda: mmap.mmap(number, 0, offset=1 << 20))
    tell("far", lambda: mmap.mmap(number, 1, offset=1 << 20))
    tell("odd", lambda: mmap.mmap(number, 1, offset=1))
print(loose[-6:], mmap.ALLOCATIONGRANULARITY == mmap.PAGESIZE, mmap.error is OSError)

# A child process writes, and its parent reads.
shared = mmap.mmap(-1, mmap.PAGESIZE)
child = os.fork()
if child == 0:
    shared.write(b"from the child")
    os._exit(0)
os.waitpid(child, 0)
print(shared[:14], shared.tell())

# A page after the first one.
with open(path, "wb") as file:
    file.write(b"a" * mmap.PAGESIZE + b"b" * 100)
with open(path, "r+b") as file:
    second = mmap.mmap(file.fileno(), 0, offset=mmap.PAGESIZE)
    second[0] = 99
    second.flush()
print(len(second), second[:3], second.size() == mmap.PAGESIZE + 100)
with open(path, "rb") as file:
    print(file.read()[mmap.PAGESIZE - 1 : mmap.PAGESIZE + 2])
os.remove(path)
os.rmdir(folder)
