"""Archives in the format of tar: headers in three formats, packed ones, filters, and broken ones."""

import io
import os
import re
import sys
import tarfile
import tempfile
import time
from tarfile import GNU_FORMAT, PAX_FORMAT, USTAR_FORMAT, TarFile, TarInfo
from typing import Callable

os.environ["TZ"] = "UTC"
time.tzset()
n = len(sys.argv)


def said(of: Callable[[], object]) -> str:
    try:
        return ascii(of())
    except (tarfile.TarError, KeyError, OSError, ValueError) as error:
        return f"{type(error).__name__}: {error}"


def entry(name: str, type: bytes = tarfile.REGTYPE, link: str = "", mode: int = 0o644) -> TarInfo:
    made = TarInfo(name)
    made.type, made.linkname, made.mode = type, link, mode
    return made


def short(data: bytes) -> str:
    return ascii(re.sub("\0{4,}", lambda found: f"~{len(found[0])}~", data.decode("latin-1")))


def show(*all: TarInfo) -> None:
    for info in all:
        for format in (USTAR_FORMAT, GNU_FORMAT, PAX_FORMAT):
            try:
                print(short(info.tobuf(format)))
            except ValueError as error:
                print(error)


plain = entry("a/b")
print(plain.name, plain.mode, plain.uid, plain.mtime, plain.size, plain.type, plain.uname, plain.path, plain.linkpath)
print(plain.isfile(), plain.isreg(), plain.isdir(), plain.issym(), plain.islnk(), plain.isdev(), plain.offset, plain.pax_headers)
long = entry("é" * 60)
long.mtime, long.size, long.uname = 1.5, 3 * n, "ü"
odd = entry("folder", tarfile.DIRTYPE, "l" * 101, 0o4755)
odd.uid, odd.gid, odd.size, odd.mtime = 2**21, 2**21 - 1, 8**11, -1
odd.pax_headers = {"comment": "hé", "x": "1" * 88}
device = entry("c", tarfile.CHRTYPE)
device.devmajor, device.devminor = 3, 4
show(plain, long, odd, device, entry("x" * 101), entry("x/" * 60 + "y"), entry("a" * 156 + "/b"), plain.replace(name="new", uid=7, mtime=2.5))


def made(mode: str = "w", format: int = PAX_FORMAT) -> bytes:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode=mode, format=format) as tar:
        info = entry("a.txt")
        info.size, info.uname, info.gname, info.mtime = 5, "me", "us", 10**9
        tar.addfile(info, io.BytesIO(b"hello world"))
        tar.addfile(entry("d", tarfile.DIRTYPE, mode=0o755))
        tar.addfile(entry("ln", tarfile.SYMTYPE, "a.txt"))
        tar.addfile(entry("d/hard", tarfile.LNKTYPE, "a.txt"))
        tar.addfile(entry("n" * 120))
        info.name, info.mtime = "again", 2.25
        tar.addfile(info, io.BytesIO(b"12\n34"))
        if format == PAX_FORMAT and mode == "w":
            print(tar.mode, tar.name, tar.fileobj is out, tar.closed, tar.getnames(), tar.offset)
            empty = entry("e")
            empty.size = 5
            print(said(lambda: tar.addfile(empty)), said(lambda: tar.extractfile("a.txt")), said(lambda: tar.next()))
    if mode == "w":
        print(len(out.getvalue()), tar.closed, said(tar.getnames), said(lambda: tar.addfile(plain)))
    return out.getvalue()


def look(data: bytes) -> None:
    try:
        with tarfile.open(fileobj=io.BytesIO(data)) as tar:
            print([(info.name, info.size, info.offset, info.offset_data, info.mtime) for info in tar])
            for info in tar.getmembers():
                file = tar.extractfile(info)
                print(info.name[:9], None if file is None else file.read(), info.chksum, info.pax_headers, end=" ")
            print()
    except (tarfile.TarError, KeyError, OSError) as error:
        print(type(error).__name__, error)


whole = made()
for format in (USTAR_FORMAT, GNU_FORMAT):
    look(made(format=format) if format == GNU_FORMAT else b"".join([whole, whole]))
look(made("w:gz"))
look(made("w:bz2"))
with tarfile.open(fileobj=io.BytesIO(whole)) as tar:
    tar.list()
    tar.list(verbose=False)
    tar.list(members=[info for info in tar if info.isfile()])
    print(said(lambda: tar.getmember("no")), tar.getmember("d/").name, said(lambda: tar.extractfile("no")), tar.next())
    file = tar.extractfile("a.txt")
    if file is not None:
        print(file, file.name, file.mode, file.read(2), file.tell(), file.readline(), file.seek(1), file.read(), file.seek(-2, 2))
        print(file.read(1), file.readable(), file.writable(), file.seekable(), file.closed, file.close(), said(file.read))
    lines = tar.extractfile("again")
    if lines is not None:
        print([line for line in lines])
print(said(lambda: tar.getmember("a.txt")))

for data in (b"", b"x" * 600, b"abc", whole[:100], whole[:512], whole[:1100], whole[:1600], bytes(1024), whole[:3000]):
    look(data)
for at, new in ((0, b"z"), (148, b"A"), (1024, b"z"), (1024 + 148, b"A"), (512, b"x"), (2048 + 148, b"9"), (124, b"-7")):
    look(whole[:at] + new + whole[at + len(new):])
for mode in ("r:gz", "r:bz2", "r:xz", "r:", "r:tar", "r:foo", "q", "rw", "r|foo", "z|", "a:gz"):
    print(mode, said(lambda: tarfile.open(fileobj=io.BytesIO(whole), mode=mode).getnames()))
print(said(lambda: tarfile.open("nofile")), said(lambda: tarfile.open()), said(lambda: TarFile("x", "q")))
print(tarfile.is_tarfile(io.BytesIO(whole)), tarfile.is_tarfile(io.BytesIO(b"abc")), said(lambda: tarfile.is_tarfile("nofile")))

for mode in ("w|", "w|gz", "w|bz2"):
    stream = made(mode)
    print(len(stream) if mode == "w|" else stream[:4])
    with tarfile.open(fileobj=io.BytesIO(stream), mode="r|*") as tar:
        for info in tar:
            if info.isfile():
                file = tar.extractfile(info)
                print(info.name[:9], file.read() if file is not None else None)
            else:
                print(info.name[:9], info.linkname)
    with tarfile.open(fileobj=io.BytesIO(stream), mode="r" + mode[1:]) as tar:
        print(len(tar.getnames()), said(lambda: tar.extract("a.txt")), said(lambda: tar.extractfile("ln")))
print(said(lambda: tarfile.open(fileobj=io.BytesIO(whole), mode="r|gz")))

with tempfile.TemporaryDirectory() as folder:
    root = os.path.realpath(folder)
    os.chdir(root)
    for info in (
        plain, entry("/abs"), entry("//x/y", mode=0o7777), entry("../up"), entry("a/../../b"), entry("d", tarfile.DIRTYPE),
        entry("s", tarfile.SYMTYPE, "a"), entry("s", tarfile.SYMTYPE, "/etc"), entry("s", tarfile.SYMTYPE, "../x"),
        entry("d/s", tarfile.SYMTYPE, "../x"), entry("d/s", tarfile.SYMTYPE, "../../x"), entry("h", tarfile.LNKTYPE, "../a"),
        entry("h", tarfile.LNKTYPE, "a"), entry("f", tarfile.FIFOTYPE), entry("m", mode=0o111), entry("m", mode=0o477),
        entry("/s", tarfile.SYMTYPE, "a//b/./c/"), entry(".", tarfile.SYMTYPE, "x"), entry("a/..", tarfile.DIRTYPE),
        entry("s/", tarfile.SYMTYPE, "../x"),
    ):
        for filter in (tarfile.data_filter, tarfile.tar_filter):
            try:
                found = filter(info, "dest")
                print(found.name, found.linkname, found.mode if found.isreg() else "", end="; ")
            except tarfile.FilterError as error:
                print(type(error).__name__, str(error).replace(root, "ROOT"), error.tarinfo.name)
    os.umask(0o022)
    os.makedirs("src/sub/deep")
    for name, text in (("src/f", "12"), ("src/sub/g", "345"), ("src/sub/deep/h", "6" * 600)):
        with open(name, "w") as out:
            out.write(text)
    os.chmod("src/f", 0o600)
    os.symlink("f", "src/l")
    os.link("src/f", "src/zh")
    for name in ("src/f", "src/sub/g", "src/sub/deep/h", "src/sub/deep", "src/sub", "src"):
        os.utime(name, (10**9, 10**9))

    def without_g(info: TarInfo) -> TarInfo | None:
        info.uid = info.gid = 0
        info.uname = info.gname = ""
        return None if info.name.endswith("g") else info

    with tarfile.open("t.tar.gz", "w:gz") as tar:
        tar.add("src")
        tar.add("src/f", "/abs/./n//m")
        tar.add("src/sub", "only", recursive=False)
        tar.add("src/sub", arcname="some", filter=without_g)
        tar.add("t.tar.gz")
        print(tar.getnames(), said(lambda: tar.add("nofile")), tar.name == os.path.join(root, "t.tar.gz"))
        with open("src/sub/g", "rb") as source:
            info = tar.gettarinfo(arcname="z", fileobj=source)
            print(info.name, info.size, info.mtime, oct(info.mode), info.type, info.uid == os.getuid())
    with tarfile.open("t.tar.gz") as tar:
        for info in tar:
            print(info.name, info.size, info.type, oct(info.mode), info.linkname)
        print(tar.extractall("out"), tar.extract("src/f", "one"), said(lambda: tar.extract("no")))
        tar.extractall("picked", members=[info for info in tar.getmembers() if "sub" in info.name], filter="tar")
        tar.extractall("chosen", filter=lambda info, path: info.replace(name="n/" + info.name) if info.isdir() else None)
        print(said(lambda: tar.extractall(filter="nothing")))
    for place, folders, files in os.walk("."):
        folders.sort()
        for name in sorted(folders + files):
            path = os.path.join(place, name)
            state = os.lstat(path)
            print(path, oct(state.st_mode), state.st_mtime == 10**9, state.st_nlink if name in files else "")
    with tarfile.open("p.tar", "w") as tar:
        tar.add("src/f")
    with tarfile.open("p.tar", "a") as tar:
        tar.add("src/sub/g", "g")
    with TarFile("p.tar") as tar:
        print(tar.getnames(), os.path.getsize("p.tar"))
    print(said(lambda: tarfile.open("p.tar", "x")), said(lambda: tarfile.open("t.tar.gz", "a")).split(":")[0])

    # An archive that wants to get out of its folder.
    bad = io.BytesIO()
    with tarfile.open(fileobj=bad, mode="w") as tar:
        tar.addfile(entry("in", tarfile.SYMTYPE, ".."))
        evil = entry("in/evil")
        evil.size = 1
        tar.addfile(evil, io.BytesIO(b"x"))
        tar.addfile(entry("lost", tarfile.LNKTYPE, "nothing"))
        tar.addfile(entry("ok"))
    for level in (0, 1, 2):
        with tarfile.open(fileobj=io.BytesIO(bad.getvalue()), errorlevel=level) as tar:
            print(level, said(lambda: tar.extractall("bad")).replace(root, "ROOT"), sorted(os.listdir("bad")))
            print(said(lambda: tar.extract("lost", "bad")), os.path.exists("evil"))
    os.chdir("/")
