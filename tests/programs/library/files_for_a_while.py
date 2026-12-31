# Only on Unix: Windows doesn't open such a file a second time.
"""Files that are only there for a while, and what deletes them."""

import os
import re
import subprocess
import sys
import tempfile
from tempfile import NamedTemporaryFile, TemporaryFile, mkstemp

n = len(sys.argv)
folder = tempfile.mkdtemp(prefix="mine")
print(os.listdir(folder), tempfile.gettempprefix(), tempfile.template, tempfile.gettempprefixb())
print(tempfile.gettempdir().encode() == tempfile.gettempdirb())

with NamedTemporaryFile("w+", suffix=".txt", prefix="notes-", dir=folder) as file:
    print(file.write("one\ntwo\n" * n), file.mode, file.encoding, file.closed)
    print(re.sub("[a-z0-9_]{8}.txt", "NAME.txt", repr(file)).replace(folder, "F"))
    print(re.sub("[a-z0-9_]{8}.txt", "NAME.txt", file.name).replace(folder, "F"))
    file.flush()
    print(open(file.name).read())
    file.seek(0)
    print([line for line in file], os.path.exists(file.name), oct(os.stat(file.name).st_mode))
    print(subprocess.run(["wc", "-l", file.name], stdout=subprocess.PIPE).stdout.split()[:1])
print(file.closed, os.path.exists(file.name), os.listdir(folder))

with NamedTemporaryFile(dir=folder) as data:
    data.write(b"abc" * n)
    print(data.tell(), data.seek(1), data.read(), data.mode, data.writable())
    print(re.sub("tmp[a-z0-9_]{8}", "NAME", repr(data)).replace(folder, "F"))
print(os.listdir(folder))

with NamedTemporaryFile("wb", dir=folder, delete=False) as kept:
    print(kept.write(b"kept"), re.sub("tmp[a-z0-9_]{8}", "NAME", repr(kept)).replace(folder, "F"))
print(os.listdir(folder) == [os.path.basename(kept.name)], open(kept.name, "rb").read())
os.remove(kept.name)

with NamedTemporaryFile("w", dir=folder, delete_on_close=False) as late:
    late.write("late")
    late.close()
    print(open(late.name).read(), late.closed)
print(os.path.exists(late.name))


def forgotten(stays: bool) -> str:
    file = NamedTemporaryFile("w", dir=folder, delete_on_close=stays)
    print("text", file=file)
    if not stays:
        file.close()
    print(len(os.listdir(folder)))
    return file.name


for stays in (True, False):
    print(os.path.exists(forgotten(stays)), os.listdir(folder))

closed = NamedTemporaryFile(dir=folder)
closed.close()
closed.close()
print(os.listdir(folder), closed.closed)
gone = NamedTemporaryFile(dir=folder)
os.remove(gone.name)
gone.close()

with TemporaryFile() as nameless:
    nameless.write(b"12345")
    nameless.seek(2)
    print(nameless.read(), nameless.mode)
with TemporaryFile("w+", encoding="utf-8", newline="") as words:
    words.write("a\r\nb")
    words.seek(0)
    print(repr(words.read()), words.mode)

handle, path = mkstemp(".tmp", "x", folder)
print(os.path.basename(path)[0], path.endswith(".tmp"), os.path.dirname(path) == folder)
with os.fdopen(handle, "w") as out:
    out.write("through its number")
print(open(path).read())
os.replace(path, os.path.join(folder, "final"))
print(os.listdir(folder))
handle, path = tempfile.mkstemp(dir=folder)
with open(handle, "wb+") as both:
    both.write(b"xyz")
    both.seek(0)
    print(both.read())
os.unlink(path)
name = tempfile.mktemp("s", "p", folder)
print(os.path.basename(name)[0], name[-1], os.path.exists(name))
for bad in ("q", "rw"):
    try:
        NamedTemporaryFile(bad, dir=folder)
    except ValueError as error:
        print(error)
try:
    NamedTemporaryFile(dir=folder + "/none")
except FileNotFoundError as error:
    print(str(error)[:36])
print(os.listdir(folder))
os.remove(os.path.join(folder, "final"))
os.rmdir(folder)
last = NamedTemporaryFile("w", delete=n < 9)
last.write("still open at the end")
