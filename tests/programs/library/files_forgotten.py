"""Compressed files and folders for a while that nobody closes are finished when they go away."""

import bz2
import gzip
import io
import os
import sys
import tempfile
import zipfile

n = len(sys.argv)


def zipped(path: str) -> None:
    file = gzip.open(path, "wb")
    file.write(b"abc" * n)


def packed(path: str) -> None:
    file = bz2.open(path, "wb")
    file.write(b"abc" * n)


def lines(path: str) -> int:
    file = gzip.open(path, "wt")
    return file.write("one\ntwo\n" * n)


def fails(path: str) -> None:
    file = gzip.open(path, "wb")
    file.write(b"before")
    raise ValueError("after")


def replaced(first: str, second: str) -> int:
    file = gzip.open(first, "wb")
    file.write(b"first")
    file = gzip.open(second, "wb")
    file.write(b"second")
    return os.path.getsize(first)


def folder() -> str:
    made = tempfile.TemporaryDirectory()
    with open(os.path.join(made.name, "file"), "w") as file:
        file.write("x")
    print(os.listdir(made.name))
    return made.name


with tempfile.TemporaryDirectory() as place:
    paths = [os.path.join(place, name) for name in ("a.gz", "a.bz2", "b.gz", "c.gz", "d.gz", "e.gz")]
    zipped(paths[0])
    packed(paths[1])
    print(lines(paths[2]))
    try:
        fails(paths[3])
    except ValueError as error:
        print(error)
    print(replaced(paths[4], paths[5]) > 20)
    print(bz2.open(paths[1]).read())
    print([gzip.open(path).read() for path in paths if path.endswith(".gz")])
print(os.path.exists(folder()))


def forget_gzip() -> None:
    raw = io.BytesIO()
    file = gzip.GzipFile(fileobj=raw, mode="wb")
    file.write(b"x")
    raw.close()


def forget_bzip2() -> None:
    raw = io.BytesIO()
    file = bz2.BZ2File(raw, "wb")
    file.write(b"x")
    raw.close()


def forget_zip() -> None:
    raw = io.BytesIO()
    archive = zipfile.ZipFile(raw, "w")
    archive.writestr("a", "x")
    raw.close()


def forget_part() -> None:
    raw = io.BytesIO()
    archive = zipfile.ZipFile(raw, "w")
    part = archive.open("a", "w")
    part.write(b"x")
    raw.close()


for forget in (forget_gzip, forget_bzip2, forget_zip, forget_part):
    forget()
    print(forget.__name__)
