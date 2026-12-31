"""SpooledTemporaryFile: bytes and text that go to a file once there are too many of them."""

import io
import tempfile
from tempfile import SpooledTemporaryFile

print(tempfile.TMP_MAX, tempfile.tempdir)
folder = tempfile.gettempdir()
print(tempfile.tempdir == folder)

with SpooledTemporaryFile(max_size=10) as file:
    print(file.write(b"12345"), file.tell(), file.mode, file.closed)
    file.writelines([b"67\n", b"89\n", b"end"])
    print(file.tell(), file.mode, file.seek(0), file.readline(), file.read(4), file.readlines())
    file.seek(3)
    file.write(b"xyz")
    print(file.seek(-2, 2), file.read(), file.truncate(4), file.seek(0), file.read())
    print(file.readable(), file.writable(), file.seekable())
print(file.closed)
try:
    file.read()
except ValueError as error:
    print(error)

small = SpooledTemporaryFile(100)
small.write(b"a\nb\nc")
small.seek(0)
print([line for line in small], small.mode, small.fileno() > 2, small.mode, small.tell())
small.seek(1)
print(small.read())
small.truncate(3)
small.seek(0)
print(small.read(), small.isatty())
small.rollover()
small.close()

never = SpooledTemporaryFile()
never.write(b"-" * 100000)
print(never.tell(), never.mode)

with SpooledTemporaryFile(8, "w+", encoding="utf-8", newline="\n") as text:
    print(text.write("añb\n"), text.tell(), text.mode, text.encoding, text.errors)
    print(text.seek(0), text.read(2), text.tell(), text.read(1), text.tell())
    text.write("more\n")
    text.seek(0)
    print(text.readlines(), text.tell(), text.mode)
    text.seek(0)
    text.readline()
    text.write("last")
    text.seek(0)
    print(text.read(), text.seek(0, 2), text.seek(0), text.readline())
    text.seek(3)
    print(text.truncate(), text.seek(0), text.read())
    for wrong in (1, 2):
        try:
            text.seek(1, wrong)
        except io.UnsupportedOperation as error:
            print(error)

lines = SpooledTemporaryFile(mode="w+", newline="\r\n")
lines.write("a\nb\n")
lines.seek(0)
print([line for line in lines], lines.tell())
