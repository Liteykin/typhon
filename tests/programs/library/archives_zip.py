"""Archives in the format of ZIP: writing, reading, taking apart, and what is wrong with broken ones."""

import io
import os
import sys
import tempfile
import zipfile
from typing import Callable
from zipfile import ZIP_BZIP2, ZIP_DEFLATED, ZIP_STORED, BadZipFile, ZipFile, ZipInfo

n = len(sys.argv)
WHEN = (2024, 5, 6, 7, 8, 9)


def said(of: Callable[[], object]) -> str:
    try:
        return ascii(of())
    except (BadZipFile, KeyError, NotImplementedError, OSError, RuntimeError, TypeError, ValueError) as error:
        return f"{type(error).__name__}: {error}"


def made() -> bytes:
    out = io.BytesIO()
    with ZipFile(out, "w") as archive:
        archive.writestr(ZipInfo("a.txt", WHEN), "héllo" * 9 * n)
        archive.writestr(ZipInfo("dir/ä.bin", WHEN), b"\0\1" * 20, compress_type=ZIP_DEFLATED)
        archive.writestr(ZipInfo("sub/", WHEN), "")
        with archive.open(ZipInfo("large", WHEN), "w", force_zip64=True) as file:
            print(file.write(b"abc"), file.write(b"de"), file.writable(), file.closed)
            print(said(lambda: archive.writestr("x", "y")), said(lambda: archive.read("a.txt")))
            print(said(lambda: archive.open("x", "w")), said(archive.close))
        packed = ZipInfo("c", WHEN)
        packed.compress_type = ZIP_BZIP2
        packed.comment, packed.extra, packed.external_attr = b"hey", b"\x99\x99\x02\0ab", 0o755 << 16
        archive.writestr(packed, "abc")
        print(packed, packed.file_size, packed.compress_size)
        archive.comment = b"note"
    return out.getvalue()


def show(data: bytes, password: bytes | None = None) -> None:
    try:
        archive = ZipFile(io.BytesIO(data))
    except (BadZipFile, NotImplementedError) as error:
        print(type(error).__name__, error)
        return
    for info in archive.infolist():
        text = said(lambda: archive.read(info, password))
        print(ascii(info.filename), info.file_size, info.compress_size, info.header_offset, text[:160])


def changed(data: bytes, at: int, new: bytes) -> bytes:
    return data[:at] + new + data[at + len(new):]


whole = made()
print(whole)
archive = ZipFile(io.BytesIO(whole))
print(archive.filename, archive.mode, archive.comment, archive.namelist(), archive.testzip())
archive.printdir()
for info in archive.infolist():
    print(info, info.CRC, info.date_time, info.flag_bits, oct(info.external_attr), info.extra, info.comment, info.is_dir())
    print(info.create_system, info.create_version, info.extract_version, info.header_offset, archive.read(info)[:20])
print(said(lambda: archive.getinfo("no")), said(lambda: archive.read("no")), said(lambda: archive.writestr("q", "x")))
with archive.open("a.txt") as entry:
    print(entry, entry.name, entry.mode, entry.read(3), entry.tell(), entry.seek(1), entry.read(2), entry.readable(), entry.seekable())
    print(entry.seek(-3, 2), entry.read(), entry.read(), entry.seek(2), entry.seek(3, 1), entry.peek()[:4], entry.read1(2), entry.seek(9999) > 9)
print(entry, said(entry.read), said(entry.tell), said(lambda: entry.seek(0)), said(entry.readable), said(entry.readline))
one, two = archive.open("a.txt"), archive.open("a.txt")
print(one.read(4), two.read(6), one.read(3))
archive.close()
print(archive, one.read(3), said(lambda: archive.read("a.txt")), archive.fp is None, archive.namelist())
print(said(lambda: archive.testzip()), said(archive.close))
for broken in (b"", b"x" * 100, whole[:-10]):
    print(said(lambda: ZipFile(io.BytesIO(broken))))
print(said(lambda: ZipFile("nope.zip")), said(lambda: ZipFile("x", "q")), said(lambda: ZipFile(io.BytesIO(), "w", 77)))
print(said(lambda: ZipInfo("a", (1979, 1, 1, 0, 0, 0))), ZipInfo("a\0b"), ZipInfo(), ZipInfo("x/"))

small = io.BytesIO()
with ZipFile(small, "w") as archive:
    archive.writestr(ZipInfo("xx", WHEN), "12345"[:4 + n])
    archive.writestr(ZipInfo("yy", WHEN), "6789")
data = small.getvalue()
at = data.index(b"PK\1\2")
show(data)
show(b"in front" + data)
for place, new in [
    (at + 20, b"\x50"), (at + 24, b"\3"), (at + 24, b"\7"), (6, b"\x20"), (at + 8, b"\x20"), (at + 8, b"\x40"),
    (at + 42, b"\1"), (at + 42, b"\xf0"), (at + 30, b"\4"), (at + 28, b"\x40"), (26, b"\3"), (at + 47 + 46 + 42, b"\0"),
    (at + 8, b"\1"), (at + 10, b"\x63"), (at + 6, b"\x46"), (at, b"F"), (0, b"\0"), (30, b"z"), (31, b"\x84"),
    (len(data) - 10, b"\xc8"), (len(data) - 6, b"\xc8"), (35, b"7"),
]:
    print(place, new, end=" ")
    show(changed(data, place, new), b"key" if n > 5 else None)
old = data.replace(b"xx", b"\x84\xe1")
print(ZipFile(io.BytesIO(old)).namelist(), ZipFile(io.BytesIO(old), metadata_encoding="latin-1").namelist())
print(zipfile.is_zipfile(io.BytesIO(data)), zipfile.is_zipfile(io.BytesIO(data[:40])), zipfile.is_zipfile("nope"))

# Made by another program, with a password.
secret = b"".join([
    b'PK\x03\x04\x14\x00\t\x00\x08\x00\x009\xa6X\xe3Gw\xf7\x1e\x00\x00\x00%\x00\x00\x00\x02\x00\x00\x00s141\x7fIWXO\xf5\xcaa\rU\x96\xdf\xb7\xde',
    b"\xe0\xf0\n\xca'\xa2\x80\x94\xa2\xcb\xad\x08O\x8aPK\x07\x08\xe3Gw\xf7\x1e\x00\x00\x00%\x00\x00\x00PK\x03\x04\n\x00\t\x00\x00\x00\x009\xa6X\x83\x16\xdc\x8c",
    b'\r\x00\x00\x00\x01\x00\x00\x00\x02\x00\x00\x00s2M\xf1[5n\xcf\xb6#\xc4\xa0/\xc0\x96PK\x07\x08\x83\x16\xdc\x8c\r\x00\x00\x00\x01\x00\x00\x00PK\x01\x02\x1e',
    b'\x03\x14\x00\t\x00\x08\x00\x009\xa6X\xe3Gw\xf7\x1e\x00\x00\x00%\x00\x00\x00\x02\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\xa4\x81\x00\x00\x00\x00s1PK\x01\x02\x1e',
    b'\x03\n\x00\t\x00\x00\x00\x009\xa6X\x83\x16\xdc\x8c\r\x00\x00\x00\x01\x00\x00\x00\x02\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\xa4\x81N\x00\x00\x00s2PK\x05\x06\x00',
    b'\x00\x00\x00\x02\x00\x02\x00`\x00\x00\x00\x8b\x00\x00\x00\x00\x00',
])
for word in (None, b"pass", b"other", b""):
    show(secret, word)
with ZipFile(io.BytesIO(secret)) as archive:
    archive.setpassword(b"pass")
    print(archive.infolist(), archive.read("s2"), said(lambda: archive.read("s1", b"no")))

with tempfile.TemporaryDirectory() as folder:
    os.chdir(folder)
    os.makedirs("src/in")
    with open("src/in/f", "wb") as output:
        output.write(b"content" * n)
    os.chmod("src/in/f", 0o640)
    os.chmod("src/in", 0o755)
    os.utime("src/in/f", (10**9, 10**9))
    with ZipFile("t.zip", "w", ZIP_DEFLATED, compresslevel=9) as archive:
        print(archive, said(lambda: archive.read("a")))
        archive.write("src/in/f")
        archive.write("src/in", "other")
        archive.write("src/in/f", "/abs/../g", compress_type=ZIP_STORED)
        archive.mkdir("new")
        archive.writestr("now.txt", "text")
        archive.writestr("now/", "")
        print(said(lambda: archive.write("nofile")), [str(info) for info in archive.infolist()])
    with ZipFile("t.zip", "a") as archive:
        for name in ("../up", "/root", "a//b", "./k/../l"):
            archive.writestr(ZipInfo(name, WHEN), name)
        print(archive.namelist(), archive.read("g"))
    with ZipFile("t.zip") as archive:
        print(archive.extract("g", "out"), archive.extract("other/", "out"), archive.extractall("all"))
        archive.extractall("some", ["a//b", "../up"])
        archive.extractall("one", archive.infolist()[:1])
        print([os.path.relpath(archive.extract(name)) for name in archive.namelist()[-4:]])
    for place, folders, files in os.walk("."):
        folders.sort()
        print(place, folders, sorted(files))
    with ZipFile("empty.zip", "x"):
        pass
    with open("empty.zip", "rb") as file:
        print(file.read(), zipfile.is_zipfile("empty.zip"), said(lambda: ZipFile("empty.zip", "x")))
    with open("app", "wb") as output:
        output.write(b"hello")
    for comment in (b"longer", b"", b"new"):
        with ZipFile("app", "a") as archive:
            if not archive.namelist():
                archive.writestr(ZipInfo("n", WHEN), "1")
            archive.comment = comment
        with open("app", "rb") as file:
            print(file.read()[-30:])
    os.chdir("/")
