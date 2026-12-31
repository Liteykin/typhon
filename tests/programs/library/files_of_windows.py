# Only on Windows: other systems open, rename and delete files that are open.
"""Files that are open by their numbers, only there for a while, or in the way of others."""

import io
import logging
import logging.handlers
import os
import re
import shutil
import sys
import tempfile
from collections.abc import Callable
from tempfile import NamedTemporaryFile, TemporaryFile, mkstemp
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

n = len(sys.argv)
folder = os.path.realpath(tempfile.mkdtemp(prefix="mine"))
name = os.path.join(folder, "a.txt")


def shown(text: object) -> str:
    plain = str(text)
    while "\\\\" in plain:
        plain = plain.replace("\\\\", "\\")
    return re.sub("tmp[a-z0-9_]{8}", "NAME", plain.replace(folder, "FOLDER"))


def attempt(act: Callable[[], object]) -> None:
    try:
        print("ok", shown(act()))
    except OSError as error:
        print(type(error).__name__, shown(error), error.errno, error.winerror)
    except ValueError as error:
        print(type(error).__name__, shown(error))


# By their numbers.
attempt(lambda: open(77))
attempt(lambda: open(-1))
attempt(lambda: os.open(folder, os.O_RDONLY))
attempt(lambda: open(folder))
attempt(lambda: io.FileIO(folder, "r"))
file = os.open(name, os.O_RDWR | os.O_CREAT | os.O_TRUNC | os.O_BINARY)
with open(file, "w+", closefd=False) as text:
    print(text.write("héllo\nworld\n" * n), text.tell(), text.seek(0), repr(text.read()), text.truncate(3), text.seek(0))
    print(repr(text.read()), os.path.getsize(name))
os.write(file, b"more\n")
os.close(file)
with open(name, "rb") as data:
    print(data.read())
with open(name, "w", newline="\n") as plain, open(name, "a", newline="\r") as other:
    plain.write("1\n2\n")
    plain.flush()
    other.write("3\n")
print(open(name, "rb").read(), open(name).read().split("\n"))
with tempfile.SpooledTemporaryFile(8, "w+", encoding="utf-8") as spooled:
    print(spooled.write("ab\n"), spooled.tell(), spooled.mode, spooled.write("añb\nc"), spooled.tell(), spooled.mode)
    spooled.seek(0)
    for _ in range(4):
        print(repr(spooled.readline()), spooled.tell())
    print(spooled.seek(4), repr(spooled.read(2)), spooled.tell(), spooled.truncate(4), spooled.seek(0), repr(spooled.read()))
file = os.open(name, os.O_WRONLY | os.O_APPEND | os.O_TEXT)
print(os.write(file, b"by number\n"), os.lseek(file, 0, os.SEEK_END))
os.close(file)

# Files that aren't on a disk.
reads, writes = os.pipe()
os.write(writes, b"abc")
with open(reads, "rb") as pipe, open("NUL", "rb") as nothing:
    for number, data in ((reads, pipe), (nothing.fileno(), nothing)):
        print(data.seekable(), data.isatty())
        attempt(lambda: os.lseek(number, 0, os.SEEK_CUR))
        attempt(lambda: data.tell())
        attempt(lambda: data.seek(0))
        attempt(lambda: data.seek(0, os.SEEK_END))
        attempt(lambda: data.read(3))
os.close(writes)

# In the way of others.
with open(name) as held:
    attempt(lambda: os.remove(name))
    attempt(lambda: os.rename(name, name + ".new"))
    attempt(lambda: os.replace(name, name + ".new"))
    attempt(lambda: shutil.rmtree(folder))
    print(held.readline())
os.chdir(folder)
attempt(lambda: os.rmdir(folder))
os.chdir("..")
attempt(lambda: os.rename(name, folder))
attempt(lambda: os.mkdir(folder))
attempt(lambda: os.listdir(name))
attempt(lambda: os.rmdir(name))
attempt(lambda: os.remove(folder))
attempt(lambda: shutil.rmtree(name))
attempt(lambda: shutil.rmtree(folder + "/none"))
shutil.rmtree(folder + "/none", ignore_errors=True)

# Files that nobody may change, and what a program does about it.
kept = os.path.join(folder, "kept")
os.mkdir(kept)
for part in ("one", "two"):
    open(os.path.join(kept, part), "w").close()
    os.chmod(os.path.join(kept, part), 0o444)
attempt(lambda: shutil.rmtree(kept))


def allow(function: Callable[[str], object], path: str, error: BaseException) -> None:
    print(function.__name__, shown(path), shown(error))
    if function.__name__ == "unlink":
        os.chmod(path, 0o666)
        function(path)


if os.path.exists(kept):
    shutil.rmtree(kept, onexc=allow)
    print(os.listdir(kept) if os.path.exists(kept) else "gone")
shutil.rmtree(kept, True)
print(os.path.exists(kept), shutil.COPY_BUFSIZE)
disk = shutil.disk_usage(name)
print(disk.total == shutil.disk_usage(folder).total, disk.used == disk.total - disk.free)
attempt(lambda: shutil.disk_usage(folder + "/none"))

# Only there for a while.
with NamedTemporaryFile("w+", dir=folder, delete_on_close=False) as late:
    print(late.write("one\ntwo\n" * n), late.mode, late.encoding, shown(late.name))
    late.close()
    print(repr(open(late.name).read()), open(late.name, "rb").read(), late.closed)
print(os.path.exists(late.name))
with NamedTemporaryFile(dir=folder) as closed:
    closed.write(b"abc")
    print(closed.seek(1), closed.read(), shown(repr(closed)))
    attempt(lambda: open(closed.name))
print(os.listdir(folder), closed.closed)
with TemporaryFile("w+", encoding="utf-8", newline="", dir=folder) as words:
    print(words.write("a\r\nb"), words.seek(0), repr(words.read()), len(os.listdir(folder)))
handle, path = mkstemp(".tmp", "x", folder)
with os.fdopen(handle, "w") as out:
    out.write("through its number\n")
print(open(path, "rb").read())
os.remove(path)

# Paths of more than 260 letters.
deep = os.path.join(folder, *["a" * 100] * 4)
os.makedirs(deep)
for part in ("one", "two"):
    with open(os.path.join(deep, part), "w") as far:
        far.write(part)
os.rename(os.path.join(deep, "one"), os.path.join(deep, "three"))
print(os.listdir(deep), [entry.is_file() for entry in os.scandir(deep)], os.path.getsize(os.path.join(deep, "three")))
print([(entry.stat().st_mode, entry.stat().st_ino, entry.stat().st_dev, entry.inode() > 0) for entry in os.scandir(deep)])
print(len(os.path.realpath(deep)) - len(folder), os.path.samefile(deep, deep + "/."), os.path.isdir(deep))
print([(len(where) - len(folder), names, files) for where, names, files in os.walk(os.path.dirname(deep))])
attempt(lambda: open(os.path.join(deep, "none")))
print(open(shutil.copy(os.path.join(deep, "two"), os.path.join(deep, "four"))).read())
shutil.rmtree(os.path.join(folder, "a" * 100))
print(os.listdir(folder))

# Logs that go on in another file.
log = logging.getLogger("rotating")
log.setLevel(logging.DEBUG)
log.propagate = False
turning = logging.handlers.RotatingFileHandler(folder + "/a.log", maxBytes=40, backupCount=2, encoding="utf-8")
log.addHandler(turning)
for number in range(9):
    log.info("message number %d", number)
turning.close()
for entry in sorted(os.listdir(folder)):
    with open(os.path.join(folder, entry), "rb") as content:
        print(entry, content.read())
shutil.rmtree(folder)
print(os.path.exists(folder))

try:
    ZoneInfo("Europe/Berlin")
except ZoneInfoNotFoundError as error:
    print(error)
print(os.path.isdevdrive("."), os.path.isdevdrive("C:\\"), os.path.isdevdrive("Q:\\none"), os.path.isdevdrive("\\\\a\\b"))
