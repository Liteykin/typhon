"""Files without a buffer by number, asked for what they can't do, and buffers around them that somebody drops."""

import io
import os
import tempfile
from collections.abc import Callable


def said(name: str, run: Callable[[], object]) -> None:
    try:
        print(f"{name}: {run()!r}")
    except (AttributeError, OSError, ValueError, NotImplementedError) as error:
        print(f"{name}: {type(error).__name__} {error}")


class Letters(io.RawIOBase):
    def __init__(self, data: bytes) -> None:
        self.data = data

    def readable(self) -> bool:
        return True

    def writable(self) -> bool:
        return True

    def readinto(self, buffer: bytearray) -> int:
        count = min(len(buffer), len(self.data), 3)
        buffer[:count] = self.data[:count]
        self.data = self.data[count:]
        return count


class Keeps(io.RawIOBase):
    def __init__(self) -> None:
        self.kept = b""

    def writable(self) -> bool:
        return True

    def write(self, data: bytes, /) -> int:
        self.kept += bytes(data)
        return len(data)


with tempfile.TemporaryDirectory() as top:
    path = os.path.join(top, "file")
    with open(path, "wb") as file:
        file.write(b"one\ntwo\nthree\n")
    number = os.open(path, os.O_RDWR)
    with io.FileIO(number, "r+", closefd=False) as raw:
        room = bytearray(4)
        print(raw.name == number, raw.closefd, raw.mode, raw.readinto(memoryview(room)), room)
        print(raw.write(memoryview(b"TWO")), raw.seek(0), raw.readall())
        said("before the start", lambda: raw.seek(-1))
        said("an odd place", lambda: raw.seek(0, 9) >= 0)
    print(raw, raw.closed, os.lseek(number, 0, os.SEEK_SET), os.read(number, 4))
    said("closed", raw.fileno)
    os.close(number)
    said("a number that is closed", lambda: io.FileIO(number, "r"))
    said("a name that isn't closed", lambda: io.FileIO(path, closefd=False))
    said("an encoding", lambda: open(path, "rb", 0, encoding="ascii"))
    said("errors", lambda: open(path, "rb", 0, errors="strict"))
    said("a newline", lambda: open(path, "rb", 0, newline="\n"))
    said("text", lambda: open(path, "r", 0))
    with io.BufferedReader(io.FileIO(path)) as over:
        print(over.name == path, over.read(2), over.tell())
        said("shorter", lambda: over.truncate(1))
        said("shorter", over.truncate)

    def drops(is_detached: bool) -> None:
        writer = io.BufferedWriter(io.FileIO(path, "a"))
        writer.write(b"four\n")
        print(writer.name == path, os.path.getsize(path))
        if is_detached:
            writer.detach().close()
            said("detached", writer.flush)

    for is_detached in (False, True):
        drops(is_detached)
        print(os.path.getsize(path))

letters = Letters(b"abcdefgh")
said("write", lambda: letters.write(b"x"))
print(letters.read(2), letters.read(), letters.read())
said("name", lambda: io.BufferedReader(letters).name)
keeps = Keeps()
writer = io.BufferedWriter(keeps, 4)
print(writer.write(b"ab"), keeps.kept, writer.write(b"cde"), keeps.kept, writer.write(memoryview(b"f")))
said("name", lambda: writer.name)
writer.close()
print(keeps.kept, keeps.closed)
